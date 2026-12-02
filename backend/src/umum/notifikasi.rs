//! Notifikasi lonceng ke `inti.notifications`, ditulis DI DALAM transaksi perubahan.

use sqlx::{Postgres, Transaction};
use uuid::Uuid;

pub const MODUL: &str = "kegiatan";

pub async fn kirim(
    tx: &mut Transaction<'_, Postgres>,
    penerima: &[Uuid],
    kind: &str,
    judul: &str,
    isi: &str,
    link: &str,
) -> Result<(), sqlx::Error> {
    let judul: String = judul.chars().take(160).collect();
    let link: String = link.chars().take(512).collect();
    let mut sudah = std::collections::BTreeSet::new();
    for uid in penerima {
        if !sudah.insert(*uid) {
            continue;
        }
        sqlx::query(
            "INSERT INTO inti.notifications (user_id, kind, title, body, link, modul)
             VALUES ($1, $2, $3, $4, $5, $6)",
        )
        .bind(uid)
        .bind(kind)
        .bind(&judul)
        .bind(isi)
        .bind(&link)
        .bind(MODUL)
        .execute(&mut **tx)
        .await?;
    }
    Ok(())
}
