//! Alur status & persetujuan berjenjang (logika murni, tanpa basis data).
//! Tingkat: 3 = Ketua Unit, 2 = Wakil Dekan, 1 = Dekan. Urutan persetujuan 3 → 2 → 1.

use chrono::NaiveDate;
use std::collections::BTreeMap;

pub const DRAF: &str = "draf";
pub const MENUNGGU_TOR: &str = "menunggu_tor";
pub const REVISI_TOR: &str = "revisi_tor";
pub const DITOLAK: &str = "ditolak";
pub const DISETUJUI: &str = "disetujui";
pub const MENUNGGU_LAPORAN: &str = "menunggu_laporan";
pub const REVISI_LAPORAN: &str = "revisi_laporan";
pub const SELESAI: &str = "selesai";
pub const DIBATALKAN: &str = "dibatalkan";

pub const SEMUA_STATUS: [&str; 9] = [
    DRAF,
    MENUNGGU_TOR,
    REVISI_TOR,
    DITOLAK,
    DISETUJUI,
    MENUNGGU_LAPORAN,
    REVISI_LAPORAN,
    SELESAI,
    DIBATALKAN,
];

/// Status yang dihitung sebagai "kegiatan aktif" untuk beban panitia.
pub const STATUS_AKTIF: [&str; 5] = [
    MENUNGGU_TOR,
    REVISI_TOR,
    DISETUJUI,
    MENUNGGU_LAPORAN,
    REVISI_LAPORAN,
];

pub fn nama_tingkat(t: i16) -> &'static str {
    match t {
        3 => "Ketua Unit",
        2 => "Wakil Dekan",
        1 => "Dekan",
        _ => "",
    }
}

/// Fase tampilan untuk kegiatan berstatus `disetujui`.
pub fn fase(
    status: &str,
    mulai: NaiveDate,
    selesai: NaiveDate,
    hari_ini: NaiveDate,
) -> Option<&'static str> {
    if status != DISETUJUI {
        return None;
    }
    Some(if hari_ini < mulai {
        "akan_berlangsung"
    } else if hari_ini <= selesai {
        "berlangsung"
    } else {
        "perlu_laporan"
    })
}

/// Tingkat pertama yang harus menyetujui: tingkat terbesar yang terisi.
pub fn tingkat_pertama(terisi: &[i16]) -> Option<i16> {
    terisi.iter().copied().max()
}

/// Tingkat berikutnya setelah `t` menyetujui (tingkat lebih kecil yang terisi), atau `None` bila selesai.
pub fn berikutnya(t: i16, terisi: &[i16]) -> Option<i16> {
    terisi.iter().copied().filter(|&x| x < t).max()
}

/// Apakah ada pejabat di bawah tingkat `t` (yaitu tingkat bernomor lebih besar yang terisi).
pub fn ada_bawah(t: i16, terisi: &[i16]) -> bool {
    terisi.iter().any(|&x| x > t)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KembaliKe {
    Saya,
    Bawah,
}

impl KembaliKe {
    pub fn dari_str(s: &str) -> Option<Self> {
        match s {
            "saya" => Some(Self::Saya),
            "bawah" => Some(Self::Bawah),
            _ => None,
        }
    }
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Saya => "saya",
            Self::Bawah => "bawah",
        }
    }
}

/// Tingkat yang ditunggu saat pengajuan ulang setelah revisi oleh `t`.
pub fn tingkat_setelah_revisi(t: i16, kembali: KembaliKe, terisi: &[i16]) -> i16 {
    match kembali {
        KembaliKe::Saya => t,
        KembaliKe::Bawah => tingkat_pertama(terisi).unwrap_or(t),
    }
}

/// Satu baris riwayat untuk diputar ulang.
#[derive(Debug, Clone)]
pub struct Peristiwa<T: Clone> {
    pub tingkat: Option<i16>,
    pub keputusan: String,
    pub kembali_ke: Option<String>,
    pub waktu: T,
}

/// Putar ulang riwayat satu tahap → peta tingkat → waktu persetujuan yang masih berlaku.
/// Revisi "saya" membatalkan persetujuan tingkat itu saja; revisi "bawah" membatalkan
/// tingkat itu dan semua tingkat di bawahnya.
pub fn persetujuan_berlaku<T: Clone>(riwayat: &[Peristiwa<T>]) -> BTreeMap<i16, T> {
    let mut hasil: BTreeMap<i16, T> = BTreeMap::new();
    for p in riwayat {
        let Some(t) = p.tingkat else { continue };
        match p.keputusan.as_str() {
            "setujui" => {
                hasil.insert(t, p.waktu.clone());
            }
            "revisi" => {
                if p.kembali_ke.as_deref() == Some("saya") {
                    hasil.remove(&t);
                } else {
                    hasil.retain(|&k, _| k < t);
                }
            }
            "tolak" => {
                hasil.remove(&t);
            }
            _ => {}
        }
    }
    hasil
}

#[cfg(test)]
mod uji {
    use super::*;

    #[test]
    fn urutan_dengan_dan_tanpa_kaunit() {
        let lengkap = [3, 2, 1];
        assert_eq!(tingkat_pertama(&lengkap), Some(3));
        assert_eq!(berikutnya(3, &lengkap), Some(2));
        assert_eq!(berikutnya(2, &lengkap), Some(1));
        assert_eq!(berikutnya(1, &lengkap), None);
        let tanpa = [2, 1];
        assert_eq!(tingkat_pertama(&tanpa), Some(2));
        assert_eq!(berikutnya(2, &tanpa), Some(1));
    }

    #[test]
    fn pilihan_revisi() {
        let lengkap = [3, 2, 1];
        assert!(ada_bawah(1, &lengkap));
        assert!(ada_bawah(2, &lengkap));
        assert!(!ada_bawah(3, &lengkap));
        assert!(!ada_bawah(2, &[2, 1]));
        assert_eq!(tingkat_setelah_revisi(1, KembaliKe::Saya, &lengkap), 1);
        assert_eq!(tingkat_setelah_revisi(1, KembaliKe::Bawah, &lengkap), 3);
        assert_eq!(tingkat_setelah_revisi(2, KembaliKe::Bawah, &[2, 1]), 2);
    }

    #[test]
    fn fase_dari_tanggal() {
        let d = |m, dd| NaiveDate::from_ymd_opt(2026, m, dd).unwrap_or_default();
        assert_eq!(
            fase(DISETUJUI, d(12, 10), d(12, 11), d(12, 1)),
            Some("akan_berlangsung")
        );
        assert_eq!(
            fase(DISETUJUI, d(12, 10), d(12, 11), d(12, 11)),
            Some("berlangsung")
        );
        assert_eq!(
            fase(DISETUJUI, d(12, 10), d(12, 11), d(12, 12)),
            Some("perlu_laporan")
        );
        assert_eq!(fase(DRAF, d(12, 10), d(12, 11), d(12, 12)), None);
    }

    fn ev(t: i16, k: &str, kb: Option<&str>, w: u32) -> Peristiwa<u32> {
        Peristiwa {
            tingkat: Some(t),
            keputusan: k.into(),
            kembali_ke: kb.map(Into::into),
            waktu: w,
        }
    }

    #[test]
    fn putar_ulang_revisi_saya_mempertahankan_bawah() {
        let r = vec![
            ev(3, "setujui", None, 1),
            ev(2, "setujui", None, 2),
            ev(1, "revisi", Some("saya"), 3),
        ];
        let h = persetujuan_berlaku(&r);
        assert_eq!(h.get(&3), Some(&1));
        assert_eq!(h.get(&2), Some(&2));
        assert_eq!(h.get(&1), None);
    }

    #[test]
    fn putar_ulang_revisi_bawah_menghapus_bawah() {
        let r = vec![
            ev(3, "setujui", None, 1),
            ev(2, "setujui", None, 2),
            ev(1, "revisi", Some("bawah"), 3),
        ];
        let h = persetujuan_berlaku(&r);
        assert!(h.is_empty());
        let r2 = vec![
            ev(3, "setujui", None, 1),
            ev(2, "revisi", Some("saya"), 2),
            ev(2, "setujui", None, 4),
        ];
        let h2 = persetujuan_berlaku(&r2);
        assert_eq!(h2.get(&3), Some(&1));
        assert_eq!(h2.get(&2), Some(&4));
    }
}
