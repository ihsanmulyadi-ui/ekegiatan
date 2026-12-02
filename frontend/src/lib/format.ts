import type { Fase, Status } from "./types";

const BULAN = [
  "Januari", "Februari", "Maret", "April", "Mei", "Juni",
  "Juli", "Agustus", "September", "Oktober", "November", "Desember",
];
const BULAN_PENDEK = ["Jan", "Feb", "Mar", "Apr", "Mei", "Jun", "Jul", "Agu", "Sep", "Okt", "Nov", "Des"];
const HARI = ["Minggu", "Senin", "Selasa", "Rabu", "Kamis", "Jumat", "Sabtu"];

/** "2026-12-10" → "10 Desember 2026" (tanpa pengaruh zona waktu). */
export function tanggal(iso: string, pendek = false): string {
  const [y, m, d] = iso.slice(0, 10).split("-").map(Number);
  if (!y || !m || !d) return iso;
  return `${d} ${(pendek ? BULAN_PENDEK : BULAN)[m - 1]} ${y}`;
}

export function hariTanggal(iso: string): string {
  const [y, m, d] = iso.slice(0, 10).split("-").map(Number);
  const hari = HARI[new Date(Date.UTC(y, m - 1, d)).getUTCDay()];
  return `${hari}, ${tanggal(iso)}`;
}

export function rentangTanggal(mulai: string, selesai: string): string {
  return mulai === selesai ? tanggal(mulai) : `${tanggal(mulai, true)} – ${tanggal(selesai, true)}`;
}

/** Cap waktu ISO → "10 Des 2026, 08.30" dalam WIB. */
export function waktuWib(iso: string): string {
  const t = new Date(iso);
  if (Number.isNaN(t.getTime())) return iso;
  const f = new Intl.DateTimeFormat("id-ID", {
    timeZone: "Asia/Jakarta",
    day: "numeric",
    month: "short",
    year: "numeric",
    hour: "2-digit",
    minute: "2-digit",
  });
  return `${f.format(t)} WIB`;
}

export function ribuan(n: number): string {
  const s = Math.trunc(Math.abs(n)).toString().replace(/\B(?=(\d{3})+(?!\d))/g, ".");
  return n < 0 ? `-${s}` : s;
}

export function rupiah(n: number): string {
  return `Rp${ribuan(n)}`;
}

/** "1.250.000" / "Rp 1.250.000" → 1250000; kosong → 0. */
export function angkaDariTeks(t: string): number {
  const d = t.replace(/[^\d]/g, "");
  return d ? Number(d) : 0;
}

export function ukuranBerkas(b: number): string {
  if (b < 1024) return `${b} B`;
  if (b < 1024 * 1024) return `${(b / 1024).toFixed(0)} KB`;
  return `${(b / 1024 / 1024).toFixed(1).replace(".", ",")} MB`;
}

export const LABEL_STATUS: Record<Status, string> = {
  draf: "Draf",
  menunggu_tor: "Menunggu persetujuan TOR",
  revisi_tor: "Revisi TOR",
  ditolak: "Ditolak",
  disetujui: "Disetujui",
  menunggu_laporan: "Menunggu persetujuan laporan",
  revisi_laporan: "Revisi laporan",
  selesai: "Selesai",
  dibatalkan: "Dibatalkan",
};

export const LABEL_FASE: Record<Fase, string> = {
  akan_berlangsung: "Akan berlangsung",
  berlangsung: "Sedang berlangsung",
  perlu_laporan: "Perlu laporan",
};

export type Nada = "abu" | "biru" | "kuning" | "hijau" | "merah" | "ungu";

export function nadaStatus(s: Status, f: Fase | null): Nada {
  switch (s) {
    case "draf":
    case "dibatalkan":
      return "abu";
    case "menunggu_tor":
    case "menunggu_laporan":
      return "biru";
    case "revisi_tor":
    case "revisi_laporan":
      return "kuning";
    case "ditolak":
      return "merah";
    case "selesai":
      return "hijau";
    case "disetujui":
      return f === "perlu_laporan" ? "ungu" : "hijau";
  }
}

export function labelStatus(s: Status, f: Fase | null): string {
  if (s === "disetujui" && f) return LABEL_FASE[f];
  return LABEL_STATUS[s];
}

export function namaTingkat(t: number | null | undefined): string {
  return t === 3 ? "Ketua Unit" : t === 2 ? "Wakil Dekan" : t === 1 ? "Dekan" : "";
}
