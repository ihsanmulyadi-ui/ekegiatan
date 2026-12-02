//! Data referensi untuk formulir: pegawai, penyetuju, posisi panitia.

use crate::auth::{Pengguna, IZIN_AJUKAN, IZIN_BUKA, IZIN_PANTAU};
use crate::domain::beban;
use crate::error::{ApiError, Hasil};
use crate::routes::kegiatan::{kandidat, pola_cari};
use crate::state::AppState;
use axum::extract::{Query, State};
use axum::Json;
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Deserialize)]
pub struct PegawaiQuery {
    q: Option<String>,
    per_halaman: Option<i64>,
}

#[derive(FromRow)]
struct PegawaiBaris {
    id: Uuid,
    nama: String,
    nik: Option<String>,
}

pub async fn pegawai(
    State(s): State<AppState>,
    p: Pengguna,
    Query(q): Query<PegawaiQuery>,
) -> Hasil<Json<Vec<serde_json::Value>>> {
    if !(p.punya(IZIN_AJUKAN) || p.punya(IZIN_PANTAU)) {
        return Err(ApiError::TanpaIzin);
    }
    let per = q.per_halaman.unwrap_or(20).clamp(1, 50);
    let cari = q.q.filter(|x| !x.trim().is_empty()).map(|x| pola_cari(&x));
    let baris: Vec<PegawaiBaris> = sqlx::query_as(
        "SELECT id, nama, nik FROM inti.pengguna_publik
         WHERE is_active AND COALESCE(nik, '') <> ''
           AND ($1::text IS NULL OR nama ILIKE $1 OR nik ILIKE $1)
         ORDER BY nama LIMIT $2",
    )
    .bind(&cari)
    .bind(per)
    .fetch_all(&s.db)
    .await?;
    let ids: Vec<Uuid> = baris.iter().map(|b| b.id).collect();
    let bawaan = beban::batas_bawaan(&s.db).await?;
    let bb = beban::untuk(&s.db, &ids, None, bawaan).await?;
    Ok(Json(
        baris
            .into_iter()
            .map(|b| {
                let x = bb.iter().find(|x| x.user_id == b.id);
                json!({
                    "id": b.id, "nama": b.nama, "nik": b.nik,
                    "aktif_kegiatan": x.map(|x| x.aktif).unwrap_or(0),
                    "batas": x.map(|x| x.batas).unwrap_or(bawaan),
                })
            })
            .collect(),
    ))
}

pub async fn penyetuju(State(s): State<AppState>, p: Pengguna) -> Hasil<Json<serde_json::Value>> {
    p.wajib(IZIN_AJUKAN)?;
    let dekan = kandidat(&s.db, 1).await?.into_iter().next();
    Ok(Json(json!({
        "dekan": dekan,
        "wadek": kandidat(&s.db, 2).await?,
        "kaunit": kandidat(&s.db, 3).await?,
    })))
}

#[derive(Serialize, FromRow)]
pub struct Posisi {
    pub id: Uuid,
    pub nama: String,
    pub urutan: i32,
    pub aktif: bool,
    pub sistem: bool,
}

pub async fn posisi(State(s): State<AppState>, p: Pengguna) -> Hasil<Json<Vec<Posisi>>> {
    p.wajib(IZIN_BUKA)?;
    Ok(Json(
        sqlx::query_as(
            "SELECT id, nama, urutan, aktif, sistem FROM kegiatan.posisi ORDER BY urutan, nama",
        )
        .fetch_all(&s.db)
        .await?,
    ))
}
