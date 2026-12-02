//! Ringkasan dasbor & pemantauan beban panitia.

use crate::auth::{Pengguna, IZIN_BUKA, IZIN_PANTAU};
use crate::domain::alur::STATUS_AKTIF;
use crate::domain::beban;
use crate::error::Hasil;
use crate::routes::kegiatan::pola_cari;
use crate::state::AppState;
use crate::umum::waktu;
use axum::extract::{Query, State};
use axum::Json;
use serde::Deserialize;
use serde_json::{json, Map, Value};
use sqlx::FromRow;
use uuid::Uuid;

pub async fn ringkasan(State(s): State<AppState>, p: Pengguna) -> Hasil<Json<Value>> {
    p.wajib(IZIN_BUKA)?;
    let semua = p.punya(IZIN_PANTAU);
    let hari_ini = waktu::hari_ini();
    let per_status: Vec<(String, i64)> = sqlx::query_as(
        "SELECT k.status, count(*) FROM kegiatan.kegiatan k
         WHERE ($2 AND k.status <> 'draf')
            OR k.pengaju_id = $1
            OR EXISTS(SELECT 1 FROM kegiatan.panitia pa WHERE pa.kegiatan_id = k.id AND pa.user_id = $1)
            OR (k.status <> 'draf' AND EXISTS(SELECT 1 FROM kegiatan.penyetuju_kegiatan pk WHERE pk.kegiatan_id = k.id AND pk.user_id = $1))
         GROUP BY k.status",
    )
    .bind(p.id)
    .bind(semua)
    .fetch_all(&s.db)
    .await?;
    let per_fase: (i64, i64, i64) = sqlx::query_as(
        "SELECT count(*) FILTER (WHERE $3 < k.mulai),
                count(*) FILTER (WHERE $3 BETWEEN k.mulai AND k.selesai),
                count(*) FILTER (WHERE $3 > k.selesai)
         FROM kegiatan.kegiatan k
         WHERE k.status = 'disetujui' AND (
               $2
            OR k.pengaju_id = $1
            OR EXISTS(SELECT 1 FROM kegiatan.panitia pa WHERE pa.kegiatan_id = k.id AND pa.user_id = $1)
            OR EXISTS(SELECT 1 FROM kegiatan.penyetuju_kegiatan pk WHERE pk.kegiatan_id = k.id AND pk.user_id = $1))",
    )
    .bind(p.id)
    .bind(semua)
    .bind(hari_ini)
    .fetch_one(&s.db)
    .await?;
    let menunggu_saya: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM kegiatan.kegiatan k
         JOIN kegiatan.penyetuju_kegiatan pk ON pk.kegiatan_id = k.id AND pk.tingkat = k.menunggu_tingkat
         WHERE k.status IN ('menunggu_tor', 'menunggu_laporan') AND pk.user_id = $1",
    )
    .bind(p.id)
    .fetch_one(&s.db)
    .await?;
    let perlu_laporan_saya: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM kegiatan.kegiatan k
         WHERE ((k.status = 'disetujui' AND $2 >= k.selesai) OR k.status = 'revisi_laporan')
           AND (k.pengaju_id = $1 OR EXISTS(
                SELECT 1 FROM kegiatan.panitia pa JOIN kegiatan.posisi po ON po.id = pa.posisi_id
                WHERE pa.kegiatan_id = k.id AND pa.user_id = $1 AND po.sistem))",
    )
    .bind(p.id)
    .bind(hari_ini)
    .fetch_one(&s.db)
    .await?;
    let revisi_saya: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM kegiatan.kegiatan k
         WHERE k.status IN ('revisi_tor', 'revisi_laporan')
           AND (k.pengaju_id = $1 OR EXISTS(
                SELECT 1 FROM kegiatan.panitia pa JOIN kegiatan.posisi po ON po.id = pa.posisi_id
                WHERE pa.kegiatan_id = k.id AND pa.user_id = $1 AND po.sistem))",
    )
    .bind(p.id)
    .fetch_one(&s.db)
    .await?;
    let bawaan = beban::batas_bawaan(&s.db).await?;
    let beban_saya = beban::untuk(&s.db, &[p.id], None, bawaan).await?;
    let mut ps = Map::new();
    for (k, v) in per_status {
        ps.insert(k, json!(v));
    }
    Ok(Json(json!({
        "cakupan": if semua { "semua" } else { "terlibat" },
        "per_status": ps,
        "per_fase": {
            "akan_berlangsung": per_fase.0,
            "berlangsung": per_fase.1,
            "perlu_laporan": per_fase.2,
        },
        "menunggu_saya": menunggu_saya,
        "perlu_laporan_saya": perlu_laporan_saya,
        "revisi_saya": revisi_saya,
        "beban_saya": beban_saya.first().map(|b| json!({ "aktif": b.aktif, "batas": b.batas })),
    })))
}

#[derive(Deserialize)]
pub struct BebanQuery {
    q: Option<String>,
    halaman: Option<i64>,
    per_halaman: Option<i64>,
    hanya_aktif: Option<bool>,
}

#[derive(FromRow)]
struct BebanBaris {
    user_id: Uuid,
    nama: String,
    nik: Option<String>,
    aktif: i64,
    batas: i64,
    total: i64,
}

pub async fn beban(
    State(s): State<AppState>,
    p: Pengguna,
    Query(q): Query<BebanQuery>,
) -> Hasil<Json<Value>> {
    p.wajib(IZIN_PANTAU)?;
    let per = q.per_halaman.unwrap_or(25).clamp(1, 100);
    let hal = q.halaman.unwrap_or(1).max(1);
    let cari = q.q.filter(|x| !x.trim().is_empty()).map(|x| pola_cari(&x));
    let bawaan = beban::batas_bawaan(&s.db).await?;
    let status: Vec<String> = STATUS_AKTIF.iter().map(|s| s.to_string()).collect();
    let baris: Vec<BebanBaris> = sqlx::query_as(
        "SELECT u.id AS user_id, u.nama, u.nik, COALESCE(c.n, 0)::bigint AS aktif,
                COALESCE(b.batas::bigint, $3) AS batas, count(*) OVER () AS total
         FROM inti.pengguna_publik u
         LEFT JOIN (
            SELECT pa.user_id, count(DISTINCT pa.kegiatan_id) AS n FROM kegiatan.panitia pa
            JOIN kegiatan.kegiatan k ON k.id = pa.kegiatan_id
            WHERE k.status = ANY($2) GROUP BY pa.user_id
         ) c ON c.user_id = u.id
         LEFT JOIN kegiatan.batas_beban b ON b.user_id = u.id
         WHERE u.is_active AND COALESCE(u.nik, '') <> ''
           AND ($1::text IS NULL OR u.nama ILIKE $1 OR u.nik ILIKE $1)
           AND (NOT $4 OR COALESCE(c.n, 0) > 0)
         ORDER BY aktif DESC, u.nama
         LIMIT $5 OFFSET $6",
    )
    .bind(&cari)
    .bind(&status)
    .bind(bawaan)
    .bind(q.hanya_aktif.unwrap_or(false))
    .bind(per)
    .bind((hal - 1) * per)
    .fetch_all(&s.db)
    .await?;
    let total = baris.first().map(|b| b.total).unwrap_or(0);
    let ids: Vec<Uuid> = baris.iter().map(|b| b.user_id).collect();
    let kegiatan: Vec<(Uuid, Uuid, String, String)> = sqlx::query_as(
        "SELECT DISTINCT pa.user_id, k.id, k.nama, k.status FROM kegiatan.panitia pa
         JOIN kegiatan.kegiatan k ON k.id = pa.kegiatan_id
         WHERE pa.user_id = ANY($1) AND k.status = ANY($2)",
    )
    .bind(&ids)
    .bind(&status)
    .fetch_all(&s.db)
    .await?;
    let data: Vec<Value> = baris
        .into_iter()
        .map(|b| {
            let daftar: Vec<Value> = kegiatan
                .iter()
                .filter(|k| k.0 == b.user_id)
                .map(|k| json!({ "id": k.1, "nama": k.2, "status": k.3 }))
                .collect();
            json!({ "user_id": b.user_id, "nama": b.nama, "nik": b.nik, "aktif": b.aktif, "batas": b.batas, "kegiatan": daftar })
        })
        .collect();
    Ok(Json(
        json!({ "data": data, "total": total, "halaman": hal, "per_halaman": per, "batas_bawaan": bawaan }),
    ))
}
