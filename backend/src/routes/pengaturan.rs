//! Pengaturan modul (izin `kegiatan:kelola`): posisi panitia, jenjang penyetuju, batas beban.

use crate::auth::{Pengguna, IZIN_KELOLA};
use crate::domain::beban;
use crate::error::{ApiError, Hasil};
use crate::routes::referensi::Posisi;
use crate::routes::Masukan;
use crate::state::AppState;
use crate::umum::audit;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use serde::Deserialize;
use serde_json::{json, Value};
use uuid::Uuid;

#[derive(Deserialize)]
pub struct PosisiMasukan {
    nama: String,
    urutan: Option<i32>,
    aktif: Option<bool>,
}

fn rapikan_posisi(m: &mut PosisiMasukan) -> Hasil<()> {
    m.nama = m.nama.trim().to_string();
    if m.nama.is_empty() || m.nama.chars().count() > 80 {
        return Err(ApiError::validasi(
            "nama",
            "Nama posisi wajib diisi (maks 80 karakter).",
        ));
    }
    Ok(())
}

fn galat_unik(e: sqlx::Error) -> ApiError {
    if let sqlx::Error::Database(d) = &e {
        if d.is_unique_violation() {
            return ApiError::validasi("nama", "Nama posisi sudah ada.");
        }
    }
    e.into()
}

pub async fn posisi_daftar(State(s): State<AppState>, p: Pengguna) -> Hasil<Json<Vec<Value>>> {
    p.wajib(IZIN_KELOLA)?;
    let baris: Vec<(Uuid, String, i32, bool, bool, i64)> = sqlx::query_as(
        "SELECT po.id, po.nama, po.urutan, po.aktif, po.sistem,
                (SELECT count(*) FROM kegiatan.panitia pa WHERE pa.posisi_id = po.id) AS dipakai
         FROM kegiatan.posisi po ORDER BY po.urutan, po.nama",
    )
    .fetch_all(&s.db)
    .await?;
    Ok(Json(
        baris
            .into_iter()
            .map(|(id, nama, urutan, aktif, sistem, dipakai)| {
                json!({ "id": id, "nama": nama, "urutan": urutan, "aktif": aktif, "sistem": sistem, "dipakai": dipakai })
            })
            .collect(),
    ))
}

pub async fn posisi_buat(
    State(s): State<AppState>,
    p: Pengguna,
    Masukan(mut m): Masukan<PosisiMasukan>,
) -> Hasil<(StatusCode, Json<Posisi>)> {
    p.wajib(IZIN_KELOLA)?;
    rapikan_posisi(&mut m)?;
    let pos: Posisi = sqlx::query_as(
        "INSERT INTO kegiatan.posisi (nama, urutan, aktif) VALUES ($1, $2, $3)
         RETURNING id, nama, urutan, aktif, sistem",
    )
    .bind(&m.nama)
    .bind(m.urutan.unwrap_or(100))
    .bind(m.aktif.unwrap_or(true))
    .fetch_one(&s.db)
    .await
    .map_err(galat_unik)?;
    audit::catat(
        &s.db,
        &p,
        "kegiatan_pengaturan.ubah",
        "kegiatan_pengaturan",
        Some(pos.id),
        "Menambah posisi panitia",
        json!({ "objek": "posisi" }),
    )
    .await;
    Ok((StatusCode::CREATED, Json(pos)))
}

pub async fn posisi_ubah(
    State(s): State<AppState>,
    p: Pengguna,
    Path(id): Path<Uuid>,
    Masukan(mut m): Masukan<PosisiMasukan>,
) -> Hasil<Json<Posisi>> {
    p.wajib(IZIN_KELOLA)?;
    rapikan_posisi(&mut m)?;
    let sistem: bool = sqlx::query_scalar("SELECT sistem FROM kegiatan.posisi WHERE id = $1")
        .bind(id)
        .fetch_optional(&s.db)
        .await?
        .ok_or(ApiError::TidakDitemukan)?;
    if sistem {
        return Err(ApiError::validasi(
            "nama",
            "Posisi Ketua adalah posisi sistem dan tidak bisa diubah.",
        ));
    }
    let pos: Posisi = sqlx::query_as(
        "UPDATE kegiatan.posisi SET nama = $2, urutan = $3, aktif = $4 WHERE id = $1
         RETURNING id, nama, urutan, aktif, sistem",
    )
    .bind(id)
    .bind(&m.nama)
    .bind(m.urutan.unwrap_or(100))
    .bind(m.aktif.unwrap_or(true))
    .fetch_one(&s.db)
    .await
    .map_err(galat_unik)?;
    audit::catat(
        &s.db,
        &p,
        "kegiatan_pengaturan.ubah",
        "kegiatan_pengaturan",
        Some(id),
        "Mengubah posisi panitia",
        json!({ "objek": "posisi" }),
    )
    .await;
    Ok(Json(pos))
}

pub async fn posisi_hapus(
    State(s): State<AppState>,
    p: Pengguna,
    Path(id): Path<Uuid>,
) -> Hasil<StatusCode> {
    p.wajib(IZIN_KELOLA)?;
    let (sistem, dipakai): (bool, i64) = sqlx::query_as(
        "SELECT po.sistem, (SELECT count(*) FROM kegiatan.panitia pa WHERE pa.posisi_id = po.id)
         FROM kegiatan.posisi po WHERE po.id = $1",
    )
    .bind(id)
    .fetch_optional(&s.db)
    .await?
    .ok_or(ApiError::TidakDitemukan)?;
    if sistem {
        return Err(ApiError::StatusTidakSesuai(
            "Posisi Ketua tidak bisa dihapus.".into(),
        ));
    }
    if dipakai > 0 {
        return Err(ApiError::StatusTidakSesuai(
            "Posisi sudah dipakai di kegiatan. Nonaktifkan saja agar tidak muncul di formulir baru.".into(),
        ));
    }
    sqlx::query("DELETE FROM kegiatan.posisi WHERE id = $1")
        .bind(id)
        .execute(&s.db)
        .await?;
    audit::catat(
        &s.db,
        &p,
        "kegiatan_pengaturan.ubah",
        "kegiatan_pengaturan",
        Some(id),
        "Menghapus posisi panitia",
        json!({ "objek": "posisi" }),
    )
    .await;
    Ok(StatusCode::NO_CONTENT)
}

// ---------- Jenjang penyetuju ----------

pub async fn jenjang_ambil(State(s): State<AppState>, p: Pengguna) -> Hasil<Json<Value>> {
    p.wajib(IZIN_KELOLA)?;
    let pemetaan: Vec<(String, i16)> =
        sqlx::query_as("SELECT kode_jabatan, tingkat FROM kegiatan.jenjang_penyetuju ORDER BY tingkat, kode_jabatan")
            .fetch_all(&s.db)
            .await?;
    let jabatan: Vec<(String, String, i64)> = sqlx::query_as(
        "SELECT kode, min(nama), count(DISTINCT user_id) FROM inti.jabatan_pengguna GROUP BY kode ORDER BY min(urutan), kode",
    )
    .fetch_all(&s.db)
    .await?;
    Ok(Json(json!({
        "pemetaan": pemetaan.into_iter().map(|(k, t)| json!({ "kode_jabatan": k, "tingkat": t })).collect::<Vec<_>>(),
        "jabatan": jabatan.into_iter().map(|(k, n, c)| json!({ "kode": k, "nama": n, "jumlah_pengguna": c })).collect::<Vec<_>>(),
    })))
}

#[derive(Deserialize)]
pub struct JenjangMasukan {
    kode_jabatan: String,
    tingkat: i16,
}

pub async fn jenjang_simpan(
    State(s): State<AppState>,
    p: Pengguna,
    Masukan(m): Masukan<Vec<JenjangMasukan>>,
) -> Hasil<Json<Value>> {
    p.wajib(IZIN_KELOLA)?;
    if m.len() > 200 {
        return Err(ApiError::validasi("body", "Terlalu banyak baris."));
    }
    let ada: Vec<String> = sqlx::query_scalar("SELECT DISTINCT kode FROM inti.jabatan_pengguna")
        .fetch_all(&s.db)
        .await?;
    let mut lihat = std::collections::BTreeSet::new();
    for (i, j) in m.iter().enumerate() {
        if !(1..=3).contains(&j.tingkat) {
            return Err(ApiError::validasi(
                &format!("{i}.tingkat"),
                "Tingkat harus 1, 2, atau 3.",
            ));
        }
        if !ada.contains(&j.kode_jabatan) {
            return Err(ApiError::validasi(
                &format!("{i}.kode_jabatan"),
                "Kode jabatan tidak dikenal di fk-apps.",
            ));
        }
        if !lihat.insert(j.kode_jabatan.clone()) {
            return Err(ApiError::validasi(
                &format!("{i}.kode_jabatan"),
                "Kode jabatan ganda.",
            ));
        }
    }
    let mut tx = s.db.begin().await?;
    sqlx::query("DELETE FROM kegiatan.jenjang_penyetuju")
        .execute(&mut *tx)
        .await?;
    for j in &m {
        sqlx::query(
            "INSERT INTO kegiatan.jenjang_penyetuju (kode_jabatan, tingkat) VALUES ($1, $2)",
        )
        .bind(&j.kode_jabatan)
        .bind(j.tingkat)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    audit::catat(
        &s.db,
        &p,
        "kegiatan_pengaturan.ubah",
        "kegiatan_pengaturan",
        None,
        "Mengubah jenjang penyetuju",
        json!({ "objek": "jenjang", "jumlah": m.len() }),
    )
    .await;
    jenjang_ambil(State(s), p).await
}

// ---------- Batas beban ----------

pub async fn batas_ambil(State(s): State<AppState>, p: Pengguna) -> Hasil<Json<Value>> {
    p.wajib(IZIN_KELOLA)?;
    let bawaan = beban::batas_bawaan(&s.db).await?;
    let pengecualian: Vec<(Uuid, i16, Option<String>, Option<String>)> = sqlx::query_as(
        "SELECT b.user_id, b.batas, u.nama, u.nik FROM kegiatan.batas_beban b
         LEFT JOIN inti.pengguna_publik u ON u.id = b.user_id ORDER BY u.nama",
    )
    .fetch_all(&s.db)
    .await?;
    Ok(Json(json!({
        "bawaan": bawaan,
        "pengecualian": pengecualian.into_iter().map(|(id, b, n, nik)| json!({ "user_id": id, "batas": b, "nama": n, "nik": nik })).collect::<Vec<_>>(),
    })))
}

#[derive(Deserialize)]
pub struct Pengecualian {
    user_id: Uuid,
    batas: i16,
}

#[derive(Deserialize)]
pub struct BatasMasukan {
    bawaan: i64,
    #[serde(default)]
    pengecualian: Vec<Pengecualian>,
}

pub async fn batas_simpan(
    State(s): State<AppState>,
    p: Pengguna,
    Masukan(m): Masukan<BatasMasukan>,
) -> Hasil<Json<Value>> {
    p.wajib(IZIN_KELOLA)?;
    if !(1..=100).contains(&m.bawaan) {
        return Err(ApiError::validasi("bawaan", "Batas bawaan harus 1–100."));
    }
    if m.pengecualian.len() > 1000 {
        return Err(ApiError::validasi("pengecualian", "Terlalu banyak baris."));
    }
    for (i, x) in m.pengecualian.iter().enumerate() {
        if !(0..=100).contains(&x.batas) {
            return Err(ApiError::validasi(
                &format!("pengecualian.{i}.batas"),
                "Batas harus 0–100.",
            ));
        }
    }
    let mut tx = s.db.begin().await?;
    sqlx::query("UPDATE kegiatan.pengaturan SET nilai = $1 WHERE kunci = 'batas_beban_bawaan'")
        .bind(json!(m.bawaan))
        .execute(&mut *tx)
        .await?;
    sqlx::query("DELETE FROM kegiatan.batas_beban")
        .execute(&mut *tx)
        .await?;
    for x in &m.pengecualian {
        sqlx::query(
            "INSERT INTO kegiatan.batas_beban (user_id, batas) VALUES ($1, $2)
             ON CONFLICT (user_id) DO UPDATE SET batas = EXCLUDED.batas, diperbarui = now()",
        )
        .bind(x.user_id)
        .bind(x.batas)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    audit::catat(
        &s.db,
        &p,
        "kegiatan_pengaturan.ubah",
        "kegiatan_pengaturan",
        None,
        "Mengubah batas beban",
        json!({ "objek": "batas_beban" }),
    )
    .await;
    batas_ambil(State(s), p).await
}
