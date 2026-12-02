//! Rute sistem wajib fk-apps: health, profil, menu, notifikasi.

use crate::auth::Pengguna;
use crate::error::{ApiError, Hasil};
use crate::state::AppState;
use crate::umum::notifikasi::MODUL;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::FromRow;
use std::collections::BTreeMap;
use uuid::Uuid;

pub async fn health(State(s): State<AppState>) -> Response {
    let db_ok = sqlx::query_scalar::<_, i32>("SELECT 1")
        .fetch_one(&s.db)
        .await
        .is_ok();
    let body = json!({
        "status": if db_ok { "ok" } else { "galat" },
        "versi": env!("CARGO_PKG_VERSION"),
        "db": if db_ok { "ok" } else { "mati" },
    });
    let kode = if db_ok {
        StatusCode::OK
    } else {
        StatusCode::SERVICE_UNAVAILABLE
    };
    (kode, Json(body)).into_response()
}

pub async fn me(State(s): State<AppState>, p: Pengguna) -> Hasil<Json<serde_json::Value>> {
    let jabatan: Vec<(String, String)> = sqlx::query_as(
        "SELECT kode, nama FROM inti.jabatan_pengguna WHERE user_id = $1 ORDER BY urutan",
    )
    .bind(p.id)
    .fetch_all(&s.db)
    .await?;
    Ok(Json(json!({
        "id": p.id,
        "nik": p.nik,
        "username": p.username,
        "nama": p.nama,
        "jabatan": jabatan.into_iter().map(|(kode, nama)| json!({"kode": kode, "nama": nama})).collect::<Vec<_>>(),
        "izin": p.izin,
        "menyamar": p.dsm.is_some(),
    })))
}

#[derive(FromRow)]
struct MenuBaris {
    id: Uuid,
    parent_id: Option<Uuid>,
    label: String,
    path: Option<String>,
    icon: Option<String>,
    izin: Vec<String>,
}

#[derive(Serialize)]
struct MenuSimpul {
    id: Uuid,
    label: String,
    path: Option<String>,
    icon: Option<String>,
    children: Vec<MenuSimpul>,
}

pub async fn menus(State(s): State<AppState>, p: Pengguna) -> Hasil<Json<Vec<serde_json::Value>>> {
    let baris: Vec<MenuBaris> = sqlx::query_as(
        "SELECT m.id, m.parent_id, COALESCE(d.id_text, m.label_key) AS label, m.path, m.icon,
                COALESCE(array_agg(pr.name) FILTER (WHERE pr.name IS NOT NULL), '{}') AS izin
         FROM inti.menus m
         LEFT JOIN inti.dictionary d ON d.key = m.label_key
         LEFT JOIN inti.menu_permissions mp ON mp.menu_id = m.id
         LEFT JOIN inti.permissions pr ON pr.id = mp.permission_id
         WHERE m.modul = $1 AND m.is_active
         GROUP BY m.id, d.id_text
         ORDER BY m.sort_order",
    )
    .bind(MODUL)
    .fetch_all(&s.db)
    .await?;
    let terlihat: Vec<MenuBaris> = baris
        .into_iter()
        .filter(|m| m.izin.is_empty() || m.izin.iter().any(|i| p.punya(i)))
        .collect();
    let mut anak: BTreeMap<Uuid, Vec<MenuSimpul>> = BTreeMap::new();
    let mut akar: Vec<(Uuid, MenuSimpul)> = Vec::new();
    for m in terlihat {
        let simpul = MenuSimpul {
            id: m.id,
            label: m.label,
            path: m.path,
            icon: m.icon,
            children: vec![],
        };
        match m.parent_id {
            Some(pid) => anak.entry(pid).or_default().push(simpul),
            None => akar.push((m.id, simpul)),
        }
    }
    let hasil = akar
        .into_iter()
        .filter_map(|(id, mut s)| {
            s.children = anak.remove(&id).unwrap_or_default();
            // menu induk tanpa path & tanpa anak yang terlihat disembunyikan
            if s.path.is_none() && s.children.is_empty() {
                None
            } else {
                serde_json::to_value(s).ok()
            }
        })
        .collect();
    Ok(Json(hasil))
}

#[derive(Serialize, FromRow)]
struct Notif {
    id: Uuid,
    kind: String,
    title: String,
    body: Option<String>,
    link: Option<String>,
    is_read: bool,
    created_at: DateTime<Utc>,
}

#[derive(Deserialize)]
pub struct NotifQuery {
    #[serde(default)]
    batas: Option<i64>,
}

pub async fn notif_daftar(
    State(s): State<AppState>,
    p: Pengguna,
    Query(q): Query<NotifQuery>,
) -> Hasil<Json<serde_json::Value>> {
    let batas = q.batas.unwrap_or(30).clamp(1, 100);
    let data: Vec<Notif> = sqlx::query_as(
        "SELECT id, kind, title, body, link, is_read, created_at FROM inti.notifications
         WHERE user_id = $1 AND modul = $2 ORDER BY created_at DESC LIMIT $3",
    )
    .bind(p.id)
    .bind(MODUL)
    .bind(batas)
    .fetch_all(&s.db)
    .await?;
    let belum: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM inti.notifications WHERE user_id = $1 AND modul = $2 AND NOT is_read",
    )
    .bind(p.id)
    .bind(MODUL)
    .fetch_one(&s.db)
    .await?;
    Ok(Json(json!({ "data": data, "belum_dibaca": belum })))
}

pub async fn notif_baca(
    State(s): State<AppState>,
    p: Pengguna,
    Path(id): Path<Uuid>,
) -> Hasil<StatusCode> {
    let n = sqlx::query(
        "UPDATE inti.notifications SET is_read = true, read_at = now()
         WHERE id = $1 AND user_id = $2 AND modul = $3",
    )
    .bind(id)
    .bind(p.id)
    .bind(MODUL)
    .execute(&s.db)
    .await?
    .rows_affected();
    if n == 0 {
        return Err(ApiError::TidakDitemukan);
    }
    Ok(StatusCode::NO_CONTENT)
}

pub async fn notif_baca_semua(State(s): State<AppState>, p: Pengguna) -> Hasil<StatusCode> {
    sqlx::query(
        "UPDATE inti.notifications SET is_read = true, read_at = now()
         WHERE user_id = $1 AND modul = $2 AND NOT is_read",
    )
    .bind(p.id)
    .bind(MODUL)
    .execute(&s.db)
    .await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn notif_hapus(
    State(s): State<AppState>,
    p: Pengguna,
    Path(id): Path<Uuid>,
) -> Hasil<StatusCode> {
    let n =
        sqlx::query("DELETE FROM inti.notifications WHERE id = $1 AND user_id = $2 AND modul = $3")
            .bind(id)
            .bind(p.id)
            .bind(MODUL)
            .execute(&s.db)
            .await?
            .rows_affected();
    if n == 0 {
        return Err(ApiError::TidakDitemukan);
    }
    Ok(StatusCode::NO_CONTENT)
}
