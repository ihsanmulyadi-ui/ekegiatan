//! Perakitan router.

pub mod berkas;
pub mod dasbor;
pub mod dokumen;
pub mod kegiatan;
pub mod pengaturan;
pub mod referensi;
pub mod sistem;

use crate::error::ApiError;
use crate::middleware_security::header_keamanan;
use crate::state::AppState;
use axum::extract::rejection::JsonRejection;
use axum::extract::{DefaultBodyLimit, FromRequest, Request};
use axum::http::{HeaderValue, Method};
use axum::routing::{get, post, put};
use axum::Router;
use serde::de::DeserializeOwned;
use std::time::Duration;
use tower_http::cors::{AllowOrigin, CorsLayer};
use tower_http::timeout::TimeoutLayer;

/// Ekstraktor JSON yang mengubah galat parsing menjadi 422 `VALIDASI` berbahasa Indonesia.
pub struct Masukan<T>(pub T);

impl<S, T> FromRequest<S> for Masukan<T>
where
    T: DeserializeOwned,
    S: Send + Sync,
{
    type Rejection = ApiError;

    async fn from_request(req: Request, state: &S) -> Result<Self, Self::Rejection> {
        match axum::Json::<T>::from_request(req, state).await {
            Ok(axum::Json(v)) => Ok(Masukan(v)),
            Err(JsonRejection::JsonDataError(e)) => Err(ApiError::validasi(
                "body",
                &format!("Data tidak sesuai: {}", e.body_text()),
            )),
            Err(_) => Err(ApiError::validasi(
                "body",
                "Body harus berupa JSON yang valid.",
            )),
        }
    }
}

pub fn router(state: AppState) -> Router {
    let maks_unggah = state.config.berkas_maks_mb * 1024 * 1024 + 64 * 1024;
    let api = Router::new()
        .route("/api/health", get(sistem::health))
        .route("/api/auth/me", get(sistem::me))
        .route("/api/menus", get(sistem::menus))
        .route("/api/notifications", get(sistem::notif_daftar))
        .route(
            "/api/notifications/baca-semua",
            post(sistem::notif_baca_semua),
        )
        .route("/api/notifications/{id}/baca", post(sistem::notif_baca))
        .route(
            "/api/notifications/{id}",
            axum::routing::delete(sistem::notif_hapus),
        )
        .route("/api/kegiatan", get(kegiatan::daftar).post(kegiatan::buat))
        .route(
            "/api/kegiatan/{id}",
            get(kegiatan::ambil)
                .put(kegiatan::ubah)
                .delete(kegiatan::hapus),
        )
        .route("/api/kegiatan/{id}/ajukan", post(kegiatan::ajukan))
        .route("/api/kegiatan/{id}/keputusan", post(kegiatan::keputusan))
        .route("/api/kegiatan/{id}/batalkan", post(kegiatan::batalkan))
        .route("/api/kegiatan/{id}/riwayat", get(kegiatan::riwayat))
        .route("/api/kegiatan/{id}/laporan", put(kegiatan::simpan_laporan))
        .route(
            "/api/kegiatan/{id}/laporan/ajukan",
            post(kegiatan::ajukan_laporan),
        )
        .route(
            "/api/kegiatan/{id}/berkas",
            post(berkas::unggah).layer(DefaultBodyLimit::max(maks_unggah)),
        )
        .route(
            "/api/kegiatan/{id}/berkas/{berkas_id}",
            get(berkas::unduh).delete(berkas::hapus),
        )
        .route("/api/kegiatan/{id}/dokumen/{nama}", get(dokumen::pdf))
        .route("/api/referensi/pegawai", get(referensi::pegawai))
        .route("/api/referensi/penyetuju", get(referensi::penyetuju))
        .route("/api/referensi/posisi", get(referensi::posisi))
        .route("/api/dasbor/ringkasan", get(dasbor::ringkasan))
        .route("/api/beban", get(dasbor::beban))
        .route(
            "/api/pengaturan/posisi",
            get(pengaturan::posisi_daftar).post(pengaturan::posisi_buat),
        )
        .route(
            "/api/pengaturan/posisi/{id}",
            put(pengaturan::posisi_ubah).delete(pengaturan::posisi_hapus),
        )
        .route(
            "/api/pengaturan/jenjang",
            get(pengaturan::jenjang_ambil).put(pengaturan::jenjang_simpan),
        )
        .route(
            "/api/pengaturan/batas-beban",
            get(pengaturan::batas_ambil).put(pengaturan::batas_simpan),
        )
        .fallback(|| async { ApiError::TidakDitemukan });

    let mut app = Router::new()
        .route("/health", get(sistem::health))
        .merge(api)
        .layer(DefaultBodyLimit::max(1024 * 1024))
        .layer(axum::middleware::from_fn(header_keamanan))
        .layer(TimeoutLayer::with_status_code(
            axum::http::StatusCode::REQUEST_TIMEOUT,
            Duration::from_secs(30),
        ));

    let asal: Vec<HeaderValue> = state
        .config
        .cors_origins
        .iter()
        .filter_map(|o| HeaderValue::from_str(o).ok())
        .collect();
    if !asal.is_empty() {
        app = app.layer(
            CorsLayer::new()
                .allow_origin(AllowOrigin::list(asal))
                .allow_credentials(true)
                .allow_methods([Method::GET, Method::POST, Method::PUT, Method::DELETE])
                .allow_headers([
                    axum::http::header::CONTENT_TYPE,
                    axum::http::header::AUTHORIZATION,
                ]),
        );
    }
    app.with_state(state)
}
