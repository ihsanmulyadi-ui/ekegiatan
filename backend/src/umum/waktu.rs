//! Waktu bisnis memakai zona Asia/Jakarta.

use chrono::{DateTime, Datelike, NaiveDate, Utc};
use chrono_tz::Asia::Jakarta;
use chrono_tz::Tz;

pub fn sekarang() -> DateTime<Tz> {
    Utc::now().with_timezone(&Jakarta)
}

pub fn hari_ini() -> NaiveDate {
    sekarang().date_naive()
}

const HARI: [&str; 7] = [
    "Senin", "Selasa", "Rabu", "Kamis", "Jumat", "Sabtu", "Minggu",
];
const BULAN: [&str; 12] = [
    "Januari",
    "Februari",
    "Maret",
    "April",
    "Mei",
    "Juni",
    "Juli",
    "Agustus",
    "September",
    "Oktober",
    "November",
    "Desember",
];

pub fn nama_bulan(bulan: u32) -> &'static str {
    BULAN
        .get((bulan.saturating_sub(1)) as usize)
        .copied()
        .unwrap_or("")
}

/// "10 Desember 2026"
pub fn tanggal_panjang(t: NaiveDate) -> String {
    format!("{} {} {}", t.day(), nama_bulan(t.month()), t.year())
}

/// "Kamis, 10 Desember 2026"
pub fn hari_tanggal(t: NaiveDate) -> String {
    let h = HARI
        .get(t.weekday().num_days_from_monday() as usize)
        .copied()
        .unwrap_or("");
    format!("{h}, {}", tanggal_panjang(t))
}

/// Tahun ajaran dihitung dari tanggal kegiatan; tahun ajaran dimulai pada `bulan_awal`.
pub fn tahun_ajaran(t: NaiveDate, bulan_awal: u32) -> String {
    let awal = if t.month() >= bulan_awal {
        t.year()
    } else {
        t.year() - 1
    };
    format!("{}/{}", awal, awal + 1)
}

/// "08:00" → "08.00"
pub fn jam_titik(jam: &str) -> String {
    jam.replace(':', ".")
}

#[cfg(test)]
mod uji {
    use super::*;

    #[test]
    fn tahun_ajaran_mengikuti_bulan_awal() {
        let d = |y, m, dd| NaiveDate::from_ymd_opt(y, m, dd).unwrap_or_default();
        assert_eq!(tahun_ajaran(d(2026, 9, 1), 9), "2026/2027");
        assert_eq!(tahun_ajaran(d(2026, 8, 31), 9), "2025/2026");
        assert_eq!(tahun_ajaran(d(2027, 1, 15), 9), "2026/2027");
        assert_eq!(tahun_ajaran(d(2026, 8, 1), 8), "2026/2027");
    }

    #[test]
    fn format_tanggal_indonesia() {
        let d = NaiveDate::from_ymd_opt(2026, 12, 10).unwrap_or_default();
        assert_eq!(hari_tanggal(d), "Kamis, 10 Desember 2026");
        assert_eq!(jam_titik("08:30"), "08.30");
    }
}
