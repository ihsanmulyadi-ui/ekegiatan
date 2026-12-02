//! Masukan JSON & validasinya di batas sistem.

use crate::domain::teks;
use crate::error::ApiError;
use chrono::NaiveDate;
use serde::Deserialize;
use serde_json::{Map, Value};
use uuid::Uuid;

pub const MAKS_BARIS: usize = 100;
const MAKS_RUPIAH: i64 = 10_000_000_000_000;

#[derive(Debug, Deserialize, Default)]
pub struct PenyetujuMasukan {
    pub wadek_id: Option<Uuid>,
    pub kaunit_id: Option<Uuid>,
}

#[derive(Debug, Deserialize)]
pub struct PanitiaMasukan {
    pub posisi_id: Uuid,
    pub user_id: Uuid,
}

#[derive(Debug, Deserialize)]
pub struct RundownMasukan {
    pub tanggal: NaiveDate,
    pub jam: String,
    pub kegiatan: String,
    #[serde(default)]
    pub keterangan: String,
}

#[derive(Debug, Deserialize)]
pub struct AnggaranMasukan {
    pub komponen: String,
    #[serde(default)]
    pub volume: String,
    pub harga_satuan: i64,
    pub jumlah: i64,
}

#[derive(Debug, Deserialize)]
pub struct KegiatanMasukan {
    pub nama: String,
    pub tempat: String,
    pub mulai: NaiveDate,
    pub jam_mulai: String,
    pub selesai: NaiveDate,
    pub jam_selesai: String,
    #[serde(default)]
    pub pendahuluan: String,
    #[serde(default)]
    pub tujuan: String,
    #[serde(default)]
    pub bentuk_kegiatan: String,
    #[serde(default)]
    pub penutup: String,
    #[serde(default)]
    pub penyetuju: PenyetujuMasukan,
    #[serde(default)]
    pub panitia: Vec<PanitiaMasukan>,
    #[serde(default)]
    pub rundown: Vec<RundownMasukan>,
    #[serde(default)]
    pub anggaran: Vec<AnggaranMasukan>,
    pub versi: Option<i32>,
}

#[derive(Debug, Deserialize)]
pub struct LaporanMasukan {
    #[serde(default)]
    pub capaian: String,
    #[serde(default)]
    pub evaluasi: String,
    #[serde(default)]
    pub penutup_laporan: String,
    pub versi: i32,
}

#[derive(Debug, Deserialize)]
pub struct VersiMasukan {
    pub versi: i32,
}

#[derive(Debug, Deserialize)]
pub struct KeputusanMasukan {
    pub tahap: String,
    pub keputusan: String,
    #[serde(default)]
    pub catatan: String,
    pub kembali_ke: Option<String>,
    pub versi: i32,
}

#[derive(Debug, Deserialize)]
pub struct BatalMasukan {
    #[serde(default)]
    pub alasan: String,
    pub versi: i32,
}

pub fn jam_valid(j: &str) -> bool {
    let b = j.as_bytes();
    if b.len() != 5 || b.get(2) != Some(&b':') {
        return false;
    }
    let jam: u32 = j.get(0..2).and_then(|s| s.parse().ok()).unwrap_or(99);
    let menit: u32 = j.get(3..5).and_then(|s| s.parse().ok()).unwrap_or(99);
    b.iter()
        .enumerate()
        .all(|(i, c)| i == 2 || c.is_ascii_digit())
        && jam < 24
        && menit < 60
}

/// Kumpulan galat per kolom.
#[derive(Default)]
pub struct Galat(Map<String, Value>);

impl Galat {
    pub fn tambah(&mut self, kolom: impl Into<String>, pesan: &str) {
        self.0
            .entry(kolom.into())
            .or_insert_with(|| Value::String(pesan.into()));
    }
    pub fn hasil(self) -> Result<(), ApiError> {
        if self.0.is_empty() {
            Ok(())
        } else {
            Err(ApiError::Validasi(Value::Object(self.0)))
        }
    }
}

fn teks_wajib(g: &mut Galat, kolom: &str, nilai: &mut String, maks: usize) {
    *nilai = nilai.trim().to_string();
    if nilai.is_empty() {
        g.tambah(kolom, "Wajib diisi.");
    } else if nilai.chars().count() > maks {
        g.tambah(kolom, &format!("Maksimal {maks} karakter."));
    }
}

pub fn rapikan_teks_kaya(g: &mut Galat, kolom: &str, nilai: &mut String) {
    if nilai.chars().count() > teks::MAKS_TEKS_KAYA * 2 {
        g.tambah(kolom, "Teks terlalu panjang.");
        return;
    }
    let bersih = teks::sanitasi(nilai);
    if bersih.chars().count() > teks::MAKS_TEKS_KAYA {
        g.tambah(kolom, "Teks terlalu panjang (maksimal 20.000 karakter).");
    }
    *nilai = if teks::kosong(&bersih) {
        String::new()
    } else {
        bersih
    };
}

impl KegiatanMasukan {
    /// Normalisasi & validasi untuk penyimpanan draf.
    pub fn validasi(&mut self) -> Result<(), ApiError> {
        let mut g = Galat::default();
        teks_wajib(&mut g, "nama", &mut self.nama, 200);
        teks_wajib(&mut g, "tempat", &mut self.tempat, 200);
        if !jam_valid(&self.jam_mulai) {
            g.tambah("jam_mulai", "Format jam HH:MM.");
        }
        if !jam_valid(&self.jam_selesai) {
            g.tambah("jam_selesai", "Format jam HH:MM.");
        }
        if self.selesai < self.mulai {
            g.tambah(
                "selesai",
                "Tanggal selesai tidak boleh sebelum tanggal mulai.",
            );
        } else if self.selesai == self.mulai
            && jam_valid(&self.jam_mulai)
            && jam_valid(&self.jam_selesai)
            && self.jam_selesai < self.jam_mulai
        {
            g.tambah("jam_selesai", "Jam selesai tidak boleh sebelum jam mulai.");
        }
        for (kolom, nilai) in [
            ("pendahuluan", &mut self.pendahuluan),
            ("tujuan", &mut self.tujuan),
            ("bentuk_kegiatan", &mut self.bentuk_kegiatan),
            ("penutup", &mut self.penutup),
        ] {
            rapikan_teks_kaya(&mut g, kolom, nilai);
        }
        if self.panitia.len() > MAKS_BARIS {
            g.tambah("panitia", "Terlalu banyak baris panitia.");
        }
        let mut lihat = std::collections::BTreeSet::new();
        self.panitia
            .retain(|p| lihat.insert((p.posisi_id, p.user_id)));

        if self.rundown.len() > MAKS_BARIS {
            g.tambah("rundown", "Terlalu banyak baris rundown.");
        }
        for (i, r) in self.rundown.iter_mut().enumerate() {
            r.kegiatan = r.kegiatan.trim().to_string();
            r.keterangan = r.keterangan.trim().chars().take(500).collect();
            if r.kegiatan.is_empty() || r.kegiatan.chars().count() > 300 {
                g.tambah(
                    format!("rundown.{i}.kegiatan"),
                    "Wajib diisi (maks 300 karakter).",
                );
            }
            if !jam_valid(&r.jam) {
                g.tambah(format!("rundown.{i}.jam"), "Format jam HH:MM.");
            }
        }
        if self.anggaran.len() > MAKS_BARIS {
            g.tambah("anggaran", "Terlalu banyak baris anggaran.");
        }
        for (i, a) in self.anggaran.iter_mut().enumerate() {
            a.komponen = a.komponen.trim().to_string();
            a.volume = a.volume.trim().chars().take(100).collect();
            if a.komponen.is_empty() || a.komponen.chars().count() > 300 {
                g.tambah(
                    format!("anggaran.{i}.komponen"),
                    "Wajib diisi (maks 300 karakter).",
                );
            }
            if !(0..=MAKS_RUPIAH).contains(&a.harga_satuan) {
                g.tambah(format!("anggaran.{i}.harga_satuan"), "Nilai tidak valid.");
            }
            if !(0..=MAKS_RUPIAH).contains(&a.jumlah) {
                g.tambah(format!("anggaran.{i}.jumlah"), "Nilai tidak valid.");
            }
        }
        g.hasil()
    }
}

impl LaporanMasukan {
    pub fn validasi(&mut self) -> Result<(), ApiError> {
        let mut g = Galat::default();
        for (kolom, nilai) in [
            ("capaian", &mut self.capaian),
            ("evaluasi", &mut self.evaluasi),
            ("penutup_laporan", &mut self.penutup_laporan),
        ] {
            rapikan_teks_kaya(&mut g, kolom, nilai);
        }
        g.hasil()
    }
}

#[cfg(test)]
mod uji {
    use super::*;

    #[test]
    fn validasi_jam() {
        assert!(jam_valid("08:00"));
        assert!(jam_valid("23:59"));
        assert!(!jam_valid("24:00"));
        assert!(!jam_valid("8:00"));
        assert!(!jam_valid("08.00"));
        assert!(!jam_valid("0a:00"));
    }
}
