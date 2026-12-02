/** Base path modul (mis. "/kegiatan"). */
export const BASE_PATH = process.env.NEXT_PUBLIC_BASE_PATH ?? "/kegiatan";

/** Awalan URL API same-origin (= basePath). */
export const API_URL = process.env.NEXT_PUBLIC_API_URL ?? BASE_PATH;

/** URL portal fk-apps (kosong di produksi = origin yang sama). */
export const PORTAL_URL = process.env.NEXT_PUBLIC_PORTAL_URL ?? "";

/** Gabungkan basePath dengan jalur relatif modul, mis. "/dashboard" → "/kegiatan/dashboard". */
export function denganBasePath(jalur: string, base: string = BASE_PATH): string {
  const j = jalur.startsWith("/") ? jalur : `/${jalur}`;
  if (!base || base === "/") return j;
  if (j === base || j.startsWith(`${base}/`)) return j;
  return `${base}${j}`;
}

/** URL API absolut-origin untuk jalur backend, mis. "/api/kegiatan" → "/kegiatan/api/kegiatan". */
export function urlApi(jalur: string, api: string = API_URL): string {
  const j = jalur.startsWith("/") ? jalur : `/${jalur}`;
  return `${api.replace(/\/$/, "")}${j}`;
}

/** URL halaman masuk portal dengan tujuan kembali. */
export function urlMasuk(tujuan: string, portal: string = PORTAL_URL): string {
  return `${portal}/masuk?tujuan=${encodeURIComponent(tujuan)}`;
}
