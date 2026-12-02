//! Galat API berbentuk `{"error", "kode", "details"}` dengan pesan Bahasa Indonesia.

use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde_json::{json, Value};

#[derive(Debug, thiserror::Error)]
pub enum ApiError {
    #[error("tidak masuk")]
    TidakMasuk,
    #[error("tanpa izin")]
    TanpaIzin,
    #[error("bukan penyetuju")]
    BukanPenyetuju,
    #[error("tidak ditemukan")]
    TidakDitemukan,
    #[error("status tidak sesuai: {0}")]
    StatusTidakSesuai(String),
    #[error("versi bentrok")]
    VersiBentrok,
    #[error("validasi")]
    Validasi(Value),
    #[error("beban penuh")]
    BebanPenuh(Value),
    #[error("berkas ditolak: {0}")]
    BerkasDitolak(String),
    #[error("berkas terlalu besar")]
    BerkasTerlaluBesar,
    #[error("layanan tidak tersedia: {0}")]
    TidakTersedia(String),
    #[error("galat internal: {0}")]
    Internal(String),
}

pub type Hasil<T> = Result<T, ApiError>;

impl ApiError {
    pub fn validasi(kolom: &str, pesan: &str) -> Self {
        ApiError::Validasi(json!({ kolom: pesan }))
    }
    pub fn internal(e: impl std::fmt::Display) -> Self {
        ApiError::Internal(e.to_string())
    }
}

impl From<sqlx::Error> for ApiError {
    fn from(e: sqlx::Error) -> Self {
        match e {
            sqlx::Error::RowNotFound => ApiError::TidakDitemukan,
            other => ApiError::Internal(other.to_string()),
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, pesan, kode, details): (StatusCode, String, &str, Option<Value>) = match &self
        {
            ApiError::TidakMasuk => (
                StatusCode::UNAUTHORIZED,
                "Sesi Anda berakhir. Silakan masuk kembali.".into(),
                "TIDAK_MASUK",
                None,
            ),
            ApiError::TanpaIzin => (
                StatusCode::FORBIDDEN,
                "Anda tidak memiliki izin untuk tindakan ini.".into(),
                "TANPA_IZIN",
                None,
            ),
            ApiError::BukanPenyetuju => (
                StatusCode::FORBIDDEN,
                "Kegiatan ini tidak sedang menunggu persetujuan Anda.".into(),
                "BUKAN_PENYETUJU",
                None,
            ),
            ApiError::TidakDitemukan => (
                StatusCode::NOT_FOUND,
                "Data tidak ditemukan.".into(),
                "TIDAK_DITEMUKAN",
                None,
            ),
            ApiError::StatusTidakSesuai(p) => {
                (StatusCode::CONFLICT, p.clone(), "STATUS_TIDAK_SESUAI", None)
            }
            ApiError::VersiBentrok => (
                StatusCode::CONFLICT,
                "Data sudah diubah orang lain. Muat ulang halaman lalu coba lagi.".into(),
                "VERSI_BENTROK",
                None,
            ),
            ApiError::Validasi(d) => (
                StatusCode::UNPROCESSABLE_ENTITY,
                "Periksa kembali isian Anda.".into(),
                "VALIDASI",
                Some(d.clone()),
            ),
            ApiError::BebanPenuh(d) => (
                StatusCode::UNPROCESSABLE_ENTITY,
                "Sebagian panitia sudah mencapai batas kegiatan aktif.".into(),
                "BEBAN_PENUH",
                Some(d.clone()),
            ),
            ApiError::BerkasDitolak(p) => (
                StatusCode::UNPROCESSABLE_ENTITY,
                p.clone(),
                "BERKAS_DITOLAK",
                None,
            ),
            ApiError::BerkasTerlaluBesar => (
                StatusCode::PAYLOAD_TOO_LARGE,
                "Ukuran berkas melebihi batas.".into(),
                "BERKAS_TERLALU_BESAR",
                None,
            ),
            ApiError::TidakTersedia(d) => {
                tracing::error!("layanan tidak tersedia: {d}");
                (
                    StatusCode::SERVICE_UNAVAILABLE,
                    "Layanan sedang tidak tersedia. Coba lagi beberapa saat.".into(),
                    "TIDAK_TERSEDIA",
                    None,
                )
            }
            ApiError::Internal(d) => {
                tracing::error!("galat internal: {d}");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Terjadi kesalahan pada server.".into(),
                    "INTERNAL",
                    None,
                )
            }
        };
        let mut body = json!({ "error": pesan, "kode": kode });
        if let (Some(d), Some(obj)) = (details, body.as_object_mut()) {
            obj.insert("details".into(), d);
        }
        (status, Json(body)).into_response()
    }
}
