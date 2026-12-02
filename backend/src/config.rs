//! Konfigurasi dari variabel lingkungan. Semua rahasia hanya dari env.

use std::path::PathBuf;

#[derive(Clone, Debug)]
pub struct Config {
    pub bind_addr: String,
    pub database_url: String,
    pub migrasi_database_url: String,
    pub cors_origins: Vec<String>,
    pub inti_url: String,
    pub inti_issuer: String,
    pub modul_base_path: String,
    pub public_url: String,
    pub berkas_root: PathBuf,
    pub berkas_maks_mb: usize,
    pub jalankan_migrasi: bool,
}

#[derive(Debug, thiserror::Error)]
#[error("variabel lingkungan {0} wajib diisi")]
pub struct GalatConfig(pub &'static str);

fn wajib(k: &'static str) -> Result<String, GalatConfig> {
    match std::env::var(k) {
        Ok(v) if !v.trim().is_empty() => Ok(v),
        _ => Err(GalatConfig(k)),
    }
}

fn opsional(k: &str, bawaan: &str) -> String {
    std::env::var(k)
        .ok()
        .filter(|v| !v.trim().is_empty())
        .unwrap_or_else(|| bawaan.to_string())
}

impl Config {
    pub fn dari_env() -> Result<Self, GalatConfig> {
        let database_url = wajib("DATABASE_URL")?;
        let migrasi = opsional("KEGIATAN_MIGRASI_DATABASE_URL", "");
        Ok(Self {
            bind_addr: opsional("BIND_ADDR", "127.0.0.1:8085"),
            migrasi_database_url: if migrasi.is_empty() {
                database_url.clone()
            } else {
                migrasi
            },
            database_url,
            cors_origins: opsional("CORS_ORIGINS", "")
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect(),
            inti_url: wajib("INTI_URL")?.trim_end_matches('/').to_string(),
            inti_issuer: wajib("INTI_ISSUER")?,
            modul_base_path: opsional("MODUL_BASE_PATH", "/kegiatan"),
            public_url: opsional("PUBLIC_URL", ""),
            berkas_root: PathBuf::from(wajib("KEGIATAN_BERKAS_ROOT")?),
            berkas_maks_mb: opsional("KEGIATAN_BERKAS_MAKS_MB", "10")
                .parse()
                .unwrap_or(10),
            jalankan_migrasi: opsional("KEGIATAN_JALANKAN_MIGRASI", "true") != "false",
        })
    }
}
