//! Audit keamanan ke `inti.audit_log`: best-effort, ditulis SETELAH commit.

use crate::auth::Pengguna;
use serde_json::{json, Value};
use sqlx::PgPool;
use uuid::Uuid;

pub async fn catat(
    db: &PgPool,
    p: &Pengguna,
    action: &str,
    resource: &str,
    resource_id: Option<Uuid>,
    summary: &str,
    metadata: Value,
) {
    let mut meta = metadata;
    if let (Some(dsm), Some(obj)) = (p.dsm, meta.as_object_mut()) {
        obj.insert("dsm".into(), json!(dsm));
    }
    let hasil = sqlx::query(
        "INSERT INTO inti.audit_log (user_id, username, action, resource, resource_id, summary, metadata, ip)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
    )
    .bind(p.id)
    .bind(&p.username)
    .bind(action)
    .bind(resource)
    .bind(resource_id.map(|u| u.to_string()))
    .bind(summary)
    .bind(meta)
    .bind(&p.ip)
    .execute(db)
    .await;
    if let Err(e) = hasil {
        tracing::warn!(action, "gagal menulis audit: {e}");
    }
}
