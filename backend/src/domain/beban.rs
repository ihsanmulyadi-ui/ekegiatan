//! Beban kepanitiaan: jumlah kegiatan aktif per pegawai dibanding batasnya.

use crate::domain::alur::STATUS_AKTIF;
use sqlx::{FromRow, PgExecutor};
use uuid::Uuid;

#[derive(Debug, Clone, FromRow)]
pub struct BebanPegawai {
    pub user_id: Uuid,
    pub aktif: i64,
    pub batas: i64,
}

pub async fn batas_bawaan<'e>(db: impl PgExecutor<'e>) -> Result<i64, sqlx::Error> {
    let v: Option<serde_json::Value> = sqlx::query_scalar(
        "SELECT nilai FROM kegiatan.pengaturan WHERE kunci = 'batas_beban_bawaan'",
    )
    .fetch_optional(db)
    .await?;
    Ok(v.and_then(|v| v.as_i64()).unwrap_or(7))
}

/// Beban untuk sekumpulan pegawai, tanpa menghitung kegiatan `kecuali` (mis. kegiatan yang sedang diajukan).
pub async fn untuk<'e>(
    db: impl PgExecutor<'e>,
    pegawai: &[Uuid],
    kecuali: Option<Uuid>,
    bawaan: i64,
) -> Result<Vec<BebanPegawai>, sqlx::Error> {
    let status: Vec<String> = STATUS_AKTIF.iter().map(|s| s.to_string()).collect();
    sqlx::query_as::<_, BebanPegawai>(
        "SELECT u.uid AS user_id,
                COALESCE(c.n, 0)::bigint AS aktif,
                COALESCE(b.batas::bigint, $3) AS batas
         FROM unnest($1::uuid[]) AS u(uid)
         LEFT JOIN (
            SELECT p.user_id, count(DISTINCT p.kegiatan_id) AS n
            FROM kegiatan.panitia p
            JOIN kegiatan.kegiatan k ON k.id = p.kegiatan_id
            WHERE k.status = ANY($2) AND ($4::uuid IS NULL OR k.id <> $4)
            GROUP BY p.user_id
         ) c ON c.user_id = u.uid
         LEFT JOIN kegiatan.batas_beban b ON b.user_id = u.uid",
    )
    .bind(pegawai)
    .bind(&status)
    .bind(bawaan)
    .bind(kecuali)
    .fetch_all(db)
    .await
}
