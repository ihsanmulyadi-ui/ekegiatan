//! Ekstraktor `Pengguna`: token dari cookie `fkapps_akses` atau `Authorization: Bearer`.

use super::{lengkapi_izin, Pengguna};
use crate::error::ApiError;
use crate::state::AppState;
use axum::extract::{ConnectInfo, FromRequestParts};
use axum::http::request::Parts;
use axum::http::{header, HeaderMap};
use std::net::SocketAddr;
use uuid::Uuid;

pub const COOKIE_AKSES: &str = "fkapps_akses";

pub fn ambil_token(headers: &HeaderMap) -> Option<String> {
    for nilai in headers.get_all(header::COOKIE) {
        if let Ok(s) = nilai.to_str() {
            for bagian in s.split(';') {
                if let Some((k, v)) = bagian.trim().split_once('=') {
                    if k == COOKIE_AKSES && !v.is_empty() {
                        return Some(v.to_string());
                    }
                }
            }
        }
    }
    headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
}

pub fn ip_klien(parts: &Parts) -> String {
    let h = &parts.headers;
    if let Some(v) = h.get("x-real-ip").and_then(|v| v.to_str().ok()) {
        return v.trim().to_string();
    }
    if let Some(v) = h.get("x-forwarded-for").and_then(|v| v.to_str().ok()) {
        if let Some(pertama) = v.split(',').next() {
            return pertama.trim().to_string();
        }
    }
    parts
        .extensions
        .get::<ConnectInfo<SocketAddr>>()
        .map(|c| c.0.ip().to_string())
        .unwrap_or_default()
}

impl FromRequestParts<AppState> for Pengguna {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let token = ambil_token(&parts.headers).ok_or(ApiError::TidakMasuk)?;
        let k = state.jwks.verifikasi(&token).await?;
        let id = Uuid::parse_str(&k.sub).map_err(|_| ApiError::TidakMasuk)?;
        let izin = lengkapi_izin(&k.peran, k.izin);
        Ok(Pengguna {
            id,
            nik: k.nik,
            username: k.usr,
            nama: k.nama,
            peran: k.peran,
            jab: k.jab,
            izin,
            dsm: k.dsm.as_deref().and_then(|s| Uuid::parse_str(s).ok()),
            ip: ip_klien(parts),
        })
    }
}
