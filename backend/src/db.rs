//! Pool basis data. `search_path = kegiatan, inti` dipasang setiap koneksi.

use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use sqlx::{ConnectOptions, PgPool};
use std::str::FromStr;
use std::time::Duration;

pub async fn buat_pool(url: &str, maks: u32) -> Result<PgPool, sqlx::Error> {
    let opsi = PgConnectOptions::from_str(url)?
        .options([
            ("search_path", "kegiatan, inti"),
            ("timezone", "Asia/Jakarta"),
        ])
        .log_statements(tracing::log::LevelFilter::Trace);
    PgPoolOptions::new()
        .max_connections(maks)
        .acquire_timeout(Duration::from_secs(5))
        .connect_with(opsi)
        .await
}

/// Jalankan migrasi memakai pool pemilik skema.
pub async fn migrasi(pemilik: &PgPool) -> Result<(), sqlx::Error> {
    // Skema biasanya sudah dibuat PSITEK; buat hanya bila belum ada
    // (CREATE SCHEMA IF NOT EXISTS tetap butuh hak CREATE pada basis data).
    let ada: bool =
        sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM pg_namespace WHERE nspname = 'kegiatan')")
            .fetch_one(pemilik)
            .await?;
    if !ada {
        sqlx::query("CREATE SCHEMA kegiatan")
            .execute(pemilik)
            .await?;
    }
    sqlx::migrate!("./migrations").run(pemilik).await?;
    Ok(())
}
