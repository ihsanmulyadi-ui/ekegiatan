//! Titik masuk biner `kegiatan-api`. Sengaja tipis: muat konfigurasi lalu jalankan pustaka.

#[tokio::main]
async fn main() -> std::process::ExitCode {
    let _ = dotenvy::dotenv();
    kegiatan_api::pasang_log();
    let config = match kegiatan_api::config::Config::dari_env() {
        Ok(c) => c,
        Err(e) => {
            tracing::error!("konfigurasi tidak valid: {e}");
            return std::process::ExitCode::FAILURE;
        }
    };
    match kegiatan_api::jalankan(config).await {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(e) => {
            tracing::error!("server berhenti karena galat: {e}");
            std::process::ExitCode::FAILURE
        }
    }
}
