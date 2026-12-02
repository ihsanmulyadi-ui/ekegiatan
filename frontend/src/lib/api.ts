/**
 * Klien fetch same-origin sesuai kontrak fk-apps §3:
 * 401 → POST /api/inti/auth/segarkan sekali → ulangi; masih 401 → ke /masuk?tujuan=...
 * Token TIDAK pernah disimpan di localStorage/sessionStorage (cookie HttpOnly).
 */
import { PORTAL_URL, urlApi, urlMasuk } from "./base-path";

export type GalatDetail = Record<string, string | unknown>;

export class GalatApi extends Error {
  status: number;
  kode?: string;
  details?: GalatDetail;
  constructor(status: number, pesan: string, kode?: string, details?: GalatDetail) {
    super(pesan);
    this.status = status;
    this.kode = kode;
    this.details = details;
  }
}

type FetchFn = (input: string, init?: RequestInit) => Promise<Response>;

export interface OpsiKlien {
  fetch?: FetchFn;
  alihkan?: (url: string) => void;
  lokasiSekarang?: () => string;
}

let segarkanBerjalan: Promise<boolean> | null = null;

export function buatKlien(opsi: OpsiKlien = {}) {
  const f: FetchFn = opsi.fetch ?? ((i, init) => fetch(i, init));
  const alihkan = opsi.alihkan ?? ((url: string) => {
    window.location.href = url;
  });
  const lokasi = opsi.lokasiSekarang ?? (() => window.location.pathname + window.location.search);

  async function segarkan(): Promise<boolean> {
    if (!segarkanBerjalan) {
      segarkanBerjalan = f(`${PORTAL_URL}/api/inti/auth/segarkan`, {
        method: "POST",
        credentials: "same-origin",
      })
        .then((r) => r.ok)
        .catch(() => false)
        .finally(() => {
          setTimeout(() => {
            segarkanBerjalan = null;
          }, 0);
        });
    }
    return segarkanBerjalan;
  }

  async function mentah(jalur: string, init: RequestInit = {}): Promise<Response> {
    const kirim = () => f(urlApi(jalur), { ...init, credentials: "same-origin" });
    let res = await kirim();
    if (res.status === 401) {
      const ok = await segarkan();
      if (ok) res = await kirim();
      if (res.status === 401) {
        alihkan(urlMasuk(lokasi()));
        throw new GalatApi(401, "Sesi berakhir. Mengalihkan ke halaman masuk…", "TIDAK_MASUK");
      }
    }
    return res;
  }

  async function json<T>(jalur: string, init: RequestInit = {}): Promise<T> {
    const headers = new Headers(init.headers);
    if (init.body && !(init.body instanceof FormData) && !headers.has("content-type")) {
      headers.set("content-type", "application/json");
    }
    const res = await mentah(jalur, { ...init, headers });
    if (res.status === 204) return undefined as T;
    const teks = await res.text();
    let data: unknown = null;
    try {
      data = teks ? JSON.parse(teks) : null;
    } catch {
      data = null;
    }
    if (!res.ok) {
      const d = (data ?? {}) as { error?: string; kode?: string; details?: GalatDetail };
      throw new GalatApi(res.status, d.error ?? `Permintaan gagal (${res.status}).`, d.kode, d.details);
    }
    return data as T;
  }

  return {
    mentah,
    get: <T>(jalur: string) => json<T>(jalur),
    post: <T>(jalur: string, body?: unknown) =>
      json<T>(jalur, { method: "POST", body: body === undefined ? undefined : JSON.stringify(body) }),
    put: <T>(jalur: string, body?: unknown) =>
      json<T>(jalur, { method: "PUT", body: JSON.stringify(body ?? {}) }),
    hapus: <T>(jalur: string) => json<T>(jalur, { method: "DELETE" }),
    unggah: <T>(jalur: string, form: FormData) => json<T>(jalur, { method: "POST", body: form }),
  };
}

export const api = buatKlien();

/** Keluar: POST /api/inti/auth/keluar lalu ke /masuk. */
export async function keluar() {
  try {
    await fetch(`${PORTAL_URL}/api/inti/auth/keluar`, { method: "POST", credentials: "same-origin" });
  } finally {
    // /masuk milik portal fk-apps (di luar aplikasi Next ini), jadi navigasi penuh disengaja.
    // eslint-disable-next-line @next/next/no-location-assign-relative-destination
    window.location.href = `${PORTAL_URL}/masuk`;
  }
}

/** Pesan galat ramah untuk ditampilkan. */
export function pesanGalat(e: unknown): string {
  if (e instanceof GalatApi) return e.message;
  if (e instanceof Error) return e.message;
  return "Terjadi kesalahan.";
}
