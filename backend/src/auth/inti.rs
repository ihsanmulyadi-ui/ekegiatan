//! Verifikasi token akses inti: JWKS Ed25519 dengan cache per `kid`.

use crate::error::ApiError;
use jsonwebtoken::{Algorithm, DecodingKey, Validation};
use serde::Deserialize;
use std::collections::HashMap;
use std::time::{Duration, Instant};
use tokio::sync::Mutex;

#[derive(Debug, Clone, Deserialize)]
pub struct Klaim {
    pub iss: String,
    pub sub: String,
    #[serde(default)]
    pub nik: String,
    #[serde(default)]
    pub usr: String,
    #[serde(default)]
    pub nama: String,
    #[serde(default)]
    pub peran: Vec<String>,
    #[serde(default)]
    pub jab: Vec<String>,
    #[serde(default)]
    pub izin: Vec<String>,
    #[serde(default)]
    pub sid: String,
    #[serde(default)]
    pub dsm: Option<String>,
    pub exp: i64,
}

#[derive(Deserialize)]
struct JwksDok {
    keys: Vec<JwkEd>,
}

#[derive(Deserialize)]
struct JwkEd {
    kid: Option<String>,
    x: Option<String>,
}

struct Isi {
    kunci: HashMap<String, DecodingKey>,
    terakhir_ambil: Option<Instant>,
}

pub struct Jwks {
    url: Option<String>,
    issuer: String,
    http: reqwest::Client,
    isi: Mutex<Isi>,
}

const JEDA_AMBIL_ULANG: Duration = Duration::from_secs(30);

impl Jwks {
    pub fn baru(inti_url: &str, issuer: &str) -> Result<Self, ApiError> {
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(5))
            .build()
            .map_err(ApiError::internal)?;
        Ok(Self {
            url: Some(format!("{inti_url}/api/inti/.well-known/jwks.json")),
            issuer: issuer.to_string(),
            http,
            isi: Mutex::new(Isi {
                kunci: HashMap::new(),
                terakhir_ambil: None,
            }),
        })
    }

    /// Untuk uji: kunci publik (base64url `x`) dipasang langsung, tanpa jaringan.
    pub fn tetap(issuer: &str, kunci: &[(&str, &str)]) -> Result<Self, ApiError> {
        let mut peta = HashMap::new();
        for (kid, x) in kunci {
            let dk = DecodingKey::from_ed_components(x).map_err(ApiError::internal)?;
            peta.insert((*kid).to_string(), dk);
        }
        Ok(Self {
            url: None,
            issuer: issuer.to_string(),
            http: reqwest::Client::new(),
            isi: Mutex::new(Isi {
                kunci: peta,
                terakhir_ambil: Some(Instant::now()),
            }),
        })
    }

    async fn kunci_untuk(&self, kid: &str) -> Result<DecodingKey, ApiError> {
        let mut isi = self.isi.lock().await;
        if let Some(k) = isi.kunci.get(kid) {
            return Ok(k.clone());
        }
        let boleh_ambil = isi
            .terakhir_ambil
            .is_none_or(|t| t.elapsed() >= JEDA_AMBIL_ULANG);
        let Some(url) = self.url.as_ref() else {
            return Err(ApiError::TidakMasuk);
        };
        if !boleh_ambil {
            return Err(ApiError::TidakMasuk);
        }
        isi.terakhir_ambil = Some(Instant::now());
        let dok: JwksDok = self
            .http
            .get(url)
            .send()
            .await
            .and_then(|r| r.error_for_status())
            .map_err(|e| ApiError::TidakTersedia(format!("JWKS: {e}")))?
            .json()
            .await
            .map_err(|e| ApiError::TidakTersedia(format!("JWKS: {e}")))?;
        let mut baru = HashMap::new();
        for k in dok.keys {
            if let (Some(kid), Some(x)) = (k.kid, k.x) {
                match DecodingKey::from_ed_components(&x) {
                    Ok(dk) => {
                        baru.insert(kid, dk);
                    }
                    Err(e) => tracing::warn!("kunci JWKS {kid} diabaikan: {e}"),
                }
            }
        }
        isi.kunci = baru;
        isi.kunci.get(kid).cloned().ok_or(ApiError::TidakMasuk)
    }

    /// Verifikasi tanda tangan, `exp`, dan `iss`.
    pub async fn verifikasi(&self, token: &str) -> Result<Klaim, ApiError> {
        let header = jsonwebtoken::decode_header(token).map_err(|_| ApiError::TidakMasuk)?;
        if header.alg != Algorithm::EdDSA {
            return Err(ApiError::TidakMasuk);
        }
        let kid = header.kid.ok_or(ApiError::TidakMasuk)?;
        let kunci = self.kunci_untuk(&kid).await?;
        let mut v = Validation::new(Algorithm::EdDSA);
        v.set_issuer(&[self.issuer.as_str()]);
        v.validate_aud = false;
        v.leeway = 30;
        v.set_required_spec_claims(&["exp", "iss", "sub"]);
        let data = jsonwebtoken::decode::<Klaim>(token, &kunci, &v).map_err(|e| {
            tracing::debug!("token ditolak: {e}");
            ApiError::TidakMasuk
        })?;
        Ok(data.claims)
    }
}
