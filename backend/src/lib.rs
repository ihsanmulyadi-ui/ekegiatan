//! Backend modul eKegiatan untuk platform fk-apps FK Unisba.
#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used)]

pub mod auth;
pub mod config;
pub mod db;
pub mod domain;
pub mod error;
pub mod middleware_security;
pub mod routes;
pub mod state;
pub mod umum;

use auth::inti::Jwks;
use config::Config;
use state::AppState;
use std::net::SocketAddr;
use std::sync::Arc;

pub fn pasang_log() {
    let filter = tracing_subscriber::EnvFilter::try_from_env("LOG_LEVEL")
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info"));
    let _ = tracing_subscriber::fmt().with_env_filter(filter).try_init();
}

/// Bangun state: pool runtime, migrasi (pool pemilik), dan cache JWKS.
pub async fn bangun_state(
    config: Config,
) -> Result<AppState, Box<dyn std::error::Error + Send + Sync>> {
    if config.jalankan_migrasi {
        let pemilik = db::buat_pool(&config.migrasi_database_url, 2).await?;
        db::migrasi(&pemilik).await?;
        pemilik.close().await;
        tracing::info!("migrasi selesai");
    }
    let pool = db::buat_pool(&config.database_url, 10).await?;
    tokio::fs::create_dir_all(&config.berkas_root).await?;
    let jwks = Jwks::baru(&config.inti_url, &config.inti_issuer)?;
    Ok(AppState {
        db: pool,
        config: Arc::new(config),
        jwks: Arc::new(jwks),
    })
}

pub async fn jalankan(config: Config) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let alamat = config.bind_addr.clone();
    let hanya_migrasi = std::env::var("KEGIATAN_HANYA_MIGRASI").is_ok_and(|v| v == "true");
    let state = bangun_state(config).await?;
    if hanya_migrasi {
        tracing::info!("KEGIATAN_HANYA_MIGRASI=true: selesai tanpa menjalankan server");
        return Ok(());
    }
    let app = routes::router(state);
    let listener = tokio::net::TcpListener::bind(&alamat).await?;
    tracing::info!("eKegiatan API mendengarkan di {alamat}");
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(async {
        let _ = tokio::signal::ctrl_c().await;
    })
    .await?;
    Ok(())
}
