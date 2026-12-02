import type { Riwayat } from "./types";

/**
 * Putar ulang riwayat satu tahap → tingkat yang persetujuannya masih berlaku (beserta waktunya).
 * Sama dengan logika backend (domain/alur.rs): revisi "saya" hanya membatalkan tingkat itu,
 * revisi "bawah" membatalkan tingkat itu dan semua tingkat di bawahnya.
 */
export function persetujuanBerlaku(riwayat: Riwayat[], tahap: "tor" | "laporan"): Map<number, string> {
  const hasil = new Map<number, string>();
  for (const r of riwayat) {
    if (r.tahap !== tahap || r.tingkat == null) continue;
    const t = r.tingkat;
    if (r.keputusan === "setujui") hasil.set(t, r.waktu);
    else if (r.keputusan === "revisi") {
      if (r.kembali_ke === "saya") hasil.delete(t);
      else for (const k of [...hasil.keys()]) if (k >= t) hasil.delete(k);
    } else if (r.keputusan === "tolak") hasil.delete(t);
  }
  return hasil;
}

/** Ada pejabat di bawah tingkat t (tingkat bernomor lebih besar)? */
export function adaBawah(t: number, terisi: number[]): boolean {
  return terisi.some((x) => x > t);
}
