//! Autentikasi & otorisasi mengikuti kontrak fk-apps (§3): JWT EdDSA dari inti.

pub mod inti;
pub mod middleware;

use crate::error::ApiError;
use std::collections::BTreeSet;
use uuid::Uuid;

pub const IZIN_BUKA: &str = "kegiatan:buka";
pub const IZIN_AJUKAN: &str = "kegiatan:ajukan";
pub const IZIN_SETUJUI: &str = "kegiatan:setujui";
pub const IZIN_PANTAU: &str = "kegiatan:pantau";
pub const IZIN_KELOLA: &str = "kegiatan:kelola";

/// Pengguna yang sudah terverifikasi untuk satu permintaan.
#[derive(Clone, Debug)]
pub struct Pengguna {
    pub id: Uuid,
    pub nik: String,
    pub username: String,
    pub nama: String,
    pub peran: Vec<String>,
    pub jab: Vec<String>,
    pub izin: BTreeSet<String>,
    /// Admin yang sedang menyamar sebagai pengguna ini (klaim `dsm`).
    pub dsm: Option<Uuid>,
    pub ip: String,
}

impl Pengguna {
    pub fn punya(&self, izin: &str) -> bool {
        self.izin.contains(izin)
    }

    /// Wajib punya izin tertentu, selain itu 403.
    pub fn wajib(&self, izin: &str) -> Result<(), ApiError> {
        if self.punya(izin) {
            Ok(())
        } else {
            Err(ApiError::TanpaIzin)
        }
    }
}

/// Melengkapi izin dari klaim. Modul ini tidak dipakai mahasiswa, sehingga peran
/// `mahasiswa` tidak diberi izin apa pun; hanya izin milik modul ini yang dipertahankan.
pub fn lengkapi_izin(peran: &[String], izin: Vec<String>) -> BTreeSet<String> {
    let _ = peran;
    izin.into_iter()
        .filter(|i| i.starts_with("kegiatan:"))
        .collect()
}
