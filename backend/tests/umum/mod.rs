//! Perangkat bantu uji integrasi: aplikasi nyata + Postgres + token EdDSA buatan uji.
//!
//! Butuh basis data yang sudah diisi `dev/inti-tiruan.sql` dan variabel:
//!   TEST_DATABASE_URL           (peran kegiatan_app)
//!   TEST_MIGRASI_DATABASE_URL   (peran kegiatan_owner)
//! Tanpa variabel itu, uji integrasi dilewati (uji unit tetap berjalan).
#![allow(dead_code, clippy::unwrap_used, clippy::expect_used)]

use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::Router;
use base64::Engine;
use ed25519_dalek::pkcs8::EncodePrivateKey;
use ed25519_dalek::SigningKey;
use http_body_util::BodyExt;
use jsonwebtoken::{Algorithm, EncodingKey, Header};
use kegiatan_api::auth::inti::Jwks;
use kegiatan_api::config::Config;
use kegiatan_api::state::AppState;
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::OnceCell;
use tower::ServiceExt;

pub const ISSUER: &str = "https://fk-apps.unisba.ac.id";
pub const KID: &str = "uji";

pub struct Uji {
    pub app: Router,
    pub kunci: EncodingKey,
    pub db: sqlx::PgPool,
}

static SIAP: OnceCell<()> = OnceCell::const_new();

pub async fn siapkan() -> Option<Uji> {
    let app_url = std::env::var("TEST_DATABASE_URL").ok()?;
    let owner_url = std::env::var("TEST_MIGRASI_DATABASE_URL").ok()?;
    SIAP.get_or_init(|| async {
        let pemilik = kegiatan_api::db::buat_pool(&owner_url, 2).await.unwrap();
        kegiatan_api::db::migrasi(&pemilik).await.unwrap();
        sqlx::raw_sql(sqlx::AssertSqlSafe(include_str!("seed_minimum.sql")))
            .execute(&pemilik)
            .await
            .unwrap();
    })
    .await;

    let mut rng = rand::rngs::OsRng;
    let sk = SigningKey::generate(&mut rng);
    let x = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(sk.verifying_key().as_bytes());
    let der = sk.to_pkcs8_der().unwrap();
    let kunci = EncodingKey::from_ed_der(der.as_bytes());

    let root: PathBuf = std::env::temp_dir().join(format!("kegiatan-uji-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&root).unwrap();
    let config = Config {
        bind_addr: "127.0.0.1:0".into(),
        database_url: app_url.clone(),
        migrasi_database_url: owner_url,
        cors_origins: vec![],
        inti_url: "http://127.0.0.1:9".into(),
        inti_issuer: ISSUER.into(),
        modul_base_path: "/kegiatan".into(),
        public_url: String::new(),
        berkas_root: root,
        berkas_maks_mb: 2,
        jalankan_migrasi: false,
    };
    let db = kegiatan_api::db::buat_pool(&app_url, 5).await.unwrap();
    let state = AppState {
        db: db.clone(),
        config: Arc::new(config),
        jwks: Arc::new(Jwks::tetap(ISSUER, &[(KID, &x)]).unwrap()),
    };
    Some(Uji {
        app: kegiatan_api::routes::router(state),
        kunci,
        db,
    })
}

impl Uji {
    /// Token untuk akun contoh: izin dibaca dari view inti, persis seperti server inti.
    pub async fn token(&self, username: &str) -> String {
        let (id, nik, nama): (uuid::Uuid, Option<String>, String) =
            sqlx::query_as("SELECT id, nik, nama FROM inti.pengguna_publik WHERE username = $1")
                .bind(username)
                .fetch_one(&self.db)
                .await
                .unwrap();
        let izin: Vec<String> =
            sqlx::query_scalar("SELECT izin FROM inti.izin_pengguna WHERE user_id = $1")
                .bind(id)
                .fetch_all(&self.db)
                .await
                .unwrap();
        self.token_klaim(json!({
            "iss": ISSUER, "sub": id, "nik": nik.unwrap_or_default(), "usr": username, "nama": nama,
            "peran": [], "jab": [], "izin": izin, "sid": "uji",
            "iat": chrono::Utc::now().timestamp(), "exp": chrono::Utc::now().timestamp() + 600,
        }))
    }

    pub fn token_klaim(&self, klaim: Value) -> String {
        let mut h = Header::new(Algorithm::EdDSA);
        h.kid = Some(KID.into());
        jsonwebtoken::encode(&h, &klaim, &self.kunci).unwrap()
    }

    pub async fn kirim(
        &self,
        token: Option<&str>,
        metode: &str,
        jalur: &str,
        body: Option<Value>,
    ) -> (StatusCode, Value) {
        let mut req = Request::builder().method(metode).uri(jalur);
        if let Some(t) = token {
            req = req.header("cookie", format!("fkapps_akses={t}"));
        }
        let req = match body {
            Some(b) => req
                .header("content-type", "application/json")
                .body(Body::from(b.to_string()))
                .unwrap(),
            None => req.body(Body::empty()).unwrap(),
        };
        let res = self.app.clone().oneshot(req).await.unwrap();
        let status = res.status();
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        let v = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
        (status, v)
    }

    pub async fn mentah(&self, token: &str, jalur: &str) -> (StatusCode, Vec<u8>, String) {
        let req = Request::builder()
            .uri(jalur)
            .header("cookie", format!("fkapps_akses={token}"))
            .body(Body::empty())
            .unwrap();
        let res = self.app.clone().oneshot(req).await.unwrap();
        let status = res.status();
        let ct = res
            .headers()
            .get("content-type")
            .map(|v| v.to_str().unwrap_or("").to_string())
            .unwrap_or_default();
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        (status, bytes.to_vec(), ct)
    }

    pub async fn id_pengguna(&self, username: &str) -> String {
        let id: uuid::Uuid =
            sqlx::query_scalar("SELECT id FROM inti.pengguna_publik WHERE username = $1")
                .bind(username)
                .fetch_one(&self.db)
                .await
                .unwrap();
        id.to_string()
    }

    pub async fn id_posisi(&self, nama: &str) -> String {
        let id: uuid::Uuid = sqlx::query_scalar("SELECT id FROM kegiatan.posisi WHERE nama = $1")
            .bind(nama)
            .fetch_one(&self.db)
            .await
            .unwrap();
        id.to_string()
    }

    /// Badan TOR contoh lengkap (kaunit opsional).
    pub async fn tor_contoh(&self, nama: &str, pakai_kaunit: bool, mulai: &str) -> Value {
        json!({
            "nama": nama, "tempat": "Aula", "mulai": mulai, "jam_mulai": "08:00",
            "selesai": mulai, "jam_selesai": "12:00",
            "pendahuluan": "<p>Latar belakang</p>", "tujuan": "<ol><li>Tujuan</li></ol>",
            "bentuk_kegiatan": "<p>Seminar</p>", "penutup": "<p>Penutup</p>",
            "penyetuju": {
                "wadek_id": self.id_pengguna("wadek1").await,
                "kaunit_id": if pakai_kaunit { Value::String(self.id_pengguna("kaunit").await) } else { Value::Null },
            },
            "panitia": [
                { "posisi_id": self.id_posisi("Ketua").await, "user_id": self.id_pengguna("dosen1").await },
                { "posisi_id": self.id_posisi("Acara").await, "user_id": self.id_pengguna("tendik2").await }
            ],
            "rundown": [{ "tanggal": mulai, "jam": "08:00", "kegiatan": "Pembukaan" }],
            "anggaran": [{ "komponen": "Konsumsi", "volume": "10 orang", "harga_satuan": 50000, "jumlah": 500000 }]
        })
    }
}
