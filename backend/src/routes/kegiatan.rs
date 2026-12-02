//! Rute kegiatan: daftar, CRUD draf, alur pengajuan & persetujuan, laporan.

use crate::auth::{Pengguna, IZIN_AJUKAN, IZIN_BUKA, IZIN_KELOLA, IZIN_PANTAU, IZIN_SETUJUI};
use crate::domain::alur::{self, KembaliKe, *};
use crate::domain::beban;
use crate::domain::kegiatan::{self as dk, Baris, Keterlibatan};
use crate::domain::masukan::*;
use crate::domain::teks;
use crate::error::{ApiError, Hasil};
use crate::routes::Masukan;
use crate::state::AppState;
use crate::umum::{audit, notifikasi, waktu};
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::Json;
use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::{FromRow, PgPool, Postgres, Transaction};
use std::collections::BTreeSet;
use uuid::Uuid;

// ------------------------------------------------------------------
// Daftar
// ------------------------------------------------------------------

#[derive(Deserialize)]
pub struct DaftarQuery {
    cakupan: Option<String>,
    status: Option<String>,
    fase: Option<String>,
    q: Option<String>,
    dari: Option<NaiveDate>,
    sampai: Option<NaiveDate>,
    halaman: Option<i64>,
    per_halaman: Option<i64>,
}

#[derive(FromRow)]
struct DaftarBaris {
    id: Uuid,
    nama: String,
    tempat: String,
    mulai: NaiveDate,
    jam_mulai: String,
    selesai: NaiveDate,
    jam_selesai: String,
    status: String,
    menunggu_tahap: Option<String>,
    menunggu_tingkat: Option<i16>,
    pengaju_id: Uuid,
    ketua_id: Option<Uuid>,
    penyetuju_menunggu_id: Option<Uuid>,
    sk_ada: bool,
    diperbarui: DateTime<Utc>,
    total: i64,
}

#[derive(Serialize)]
struct DaftarItem {
    id: Uuid,
    nama: String,
    tempat: String,
    mulai: NaiveDate,
    jam_mulai: String,
    selesai: NaiveDate,
    jam_selesai: String,
    status: String,
    fase: Option<&'static str>,
    menunggu: Option<serde_json::Value>,
    ketua: Option<dk::Orang>,
    pengaju: dk::Orang,
    sk_ada: bool,
    diperbarui: DateTime<Utc>,
}

pub fn pola_cari(q: &str) -> String {
    let aman = q
        .trim()
        .replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_");
    format!("%{aman}%")
}

pub async fn daftar(
    State(s): State<AppState>,
    p: Pengguna,
    Query(q): Query<DaftarQuery>,
) -> Hasil<Json<serde_json::Value>> {
    p.wajib(IZIN_BUKA)?;
    let cakupan = q.cakupan.as_deref().unwrap_or("terlibat");
    if !matches!(cakupan, "terlibat" | "saya" | "perlu_persetujuan" | "semua") {
        return Err(ApiError::validasi("cakupan", "Cakupan tidak dikenal."));
    }
    if cakupan == "semua" {
        p.wajib(IZIN_PANTAU)?;
    }
    let status = q.status.filter(|s| !s.is_empty());
    if let Some(st) = &status {
        if !SEMUA_STATUS.contains(&st.as_str()) {
            return Err(ApiError::validasi("status", "Status tidak dikenal."));
        }
    }
    let fase = q.fase.filter(|s| !s.is_empty());
    if let Some(f) = &fase {
        if !matches!(
            f.as_str(),
            "akan_berlangsung" | "berlangsung" | "perlu_laporan"
        ) {
            return Err(ApiError::validasi("fase", "Fase tidak dikenal."));
        }
    }
    let cari = q.q.filter(|s| !s.trim().is_empty()).map(|s| pola_cari(&s));
    let per = q.per_halaman.unwrap_or(20).clamp(1, 100);
    let hal = q.halaman.unwrap_or(1).max(1);
    let hari_ini = waktu::hari_ini();

    let baris: Vec<DaftarBaris> = sqlx::query_as(
        "SELECT k.id, k.nama, k.tempat, k.mulai, k.jam_mulai, k.selesai, k.jam_selesai, k.status,
                k.menunggu_tahap, k.menunggu_tingkat, k.pengaju_id, k.diperbarui,
                (SELECT pa.user_id FROM kegiatan.panitia pa JOIN kegiatan.posisi po ON po.id = pa.posisi_id
                  WHERE pa.kegiatan_id = k.id AND po.sistem ORDER BY pa.urutan LIMIT 1) AS ketua_id,
                (SELECT pk.user_id FROM kegiatan.penyetuju_kegiatan pk
                  WHERE pk.kegiatan_id = k.id AND pk.tingkat = k.menunggu_tingkat) AS penyetuju_menunggu_id,
                EXISTS(SELECT 1 FROM kegiatan.berkas b WHERE b.kegiatan_id = k.id AND b.jenis = 'sk') AS sk_ada,
                count(*) OVER () AS total
         FROM kegiatan.kegiatan k
         WHERE (
                $2 = 'semua'
             OR ($2 IN ('saya', 'terlibat') AND (k.pengaju_id = $1
                    OR EXISTS(SELECT 1 FROM kegiatan.panitia pa WHERE pa.kegiatan_id = k.id AND pa.user_id = $1)))
             OR ($2 = 'terlibat' AND EXISTS(SELECT 1 FROM kegiatan.penyetuju_kegiatan pk
                    WHERE pk.kegiatan_id = k.id AND pk.user_id = $1) AND k.status <> 'draf')
             OR ($2 = 'perlu_persetujuan' AND k.status IN ('menunggu_tor', 'menunggu_laporan')
                    AND EXISTS(SELECT 1 FROM kegiatan.penyetuju_kegiatan pk
                        WHERE pk.kegiatan_id = k.id AND pk.tingkat = k.menunggu_tingkat AND pk.user_id = $1))
           )
           AND ($3::text IS NULL OR k.status = $3)
           AND ($4::text IS NULL OR (k.status = 'disetujui' AND (
                    ($4 = 'akan_berlangsung' AND $8 < k.mulai)
                 OR ($4 = 'berlangsung' AND $8 BETWEEN k.mulai AND k.selesai)
                 OR ($4 = 'perlu_laporan' AND $8 > k.selesai))))
           AND ($5::text IS NULL OR k.nama ILIKE $5 OR k.tempat ILIKE $5)
           AND ($6::date IS NULL OR k.mulai >= $6)
           AND ($7::date IS NULL OR k.mulai <= $7)
           AND (k.status <> 'draf' OR k.pengaju_id = $1
                OR EXISTS(SELECT 1 FROM kegiatan.panitia pa WHERE pa.kegiatan_id = k.id AND pa.user_id = $1))
         ORDER BY k.mulai DESC, k.dibuat DESC
         LIMIT $9 OFFSET $10",
    )
    .bind(p.id)
    .bind(cakupan)
    .bind(&status)
    .bind(&fase)
    .bind(&cari)
    .bind(q.dari)
    .bind(q.sampai)
    .bind(hari_ini)
    .bind(per)
    .bind((hal - 1) * per)
    .fetch_all(&s.db)
    .await?;

    let total = baris.first().map(|b| b.total).unwrap_or(0);
    let mut ids: Vec<Uuid> = Vec::new();
    for b in &baris {
        ids.push(b.pengaju_id);
        ids.extend(b.ketua_id);
        ids.extend(b.penyetuju_menunggu_id);
    }
    let peta = dk::peta_orang(&s.db, &ids).await?;
    let data: Vec<DaftarItem> = baris
        .into_iter()
        .map(|b| DaftarItem {
            fase: alur::fase(&b.status, b.mulai, b.selesai, hari_ini),
            menunggu: match (&b.menunggu_tahap, b.menunggu_tingkat) {
                (Some(t), Some(tk)) => Some(json!({
                    "tahap": t,
                    "tingkat": tk,
                    "penyetuju": b.penyetuju_menunggu_id.map(|id| dk::orang(&peta, id)),
                })),
                _ => None,
            },
            ketua: b.ketua_id.map(|id| dk::orang(&peta, id)),
            pengaju: dk::orang(&peta, b.pengaju_id),
            id: b.id,
            nama: b.nama,
            tempat: b.tempat,
            mulai: b.mulai,
            jam_mulai: b.jam_mulai,
            selesai: b.selesai,
            jam_selesai: b.jam_selesai,
            status: b.status,
            sk_ada: b.sk_ada,
            diperbarui: b.diperbarui,
        })
        .collect();
    Ok(Json(
        json!({ "data": data, "total": total, "halaman": hal, "per_halaman": per }),
    ))
}

// ------------------------------------------------------------------
// Penyetuju & validasi referensi
// ------------------------------------------------------------------

#[derive(Debug, Clone, FromRow, Serialize)]
pub struct Kandidat {
    pub id: Uuid,
    pub nama: String,
    pub jabatan: String,
}

/// Kandidat penyetuju untuk satu tingkat: punya jabatan yang dipetakan ke tingkat itu,
/// aktif, dan memegang izin `kegiatan:setujui`.
pub async fn kandidat(db: &PgPool, tingkat: i16) -> Hasil<Vec<Kandidat>> {
    Ok(sqlx::query_as(
        "SELECT DISTINCT ON (u.id) u.id, u.nama, jp.nama AS jabatan
         FROM inti.jabatan_pengguna jp
         JOIN kegiatan.jenjang_penyetuju j ON j.kode_jabatan = jp.kode
         JOIN inti.pengguna_publik u ON u.id = jp.user_id
         WHERE j.tingkat = $1 AND u.is_active
           AND EXISTS (SELECT 1 FROM inti.izin_pengguna iz WHERE iz.user_id = u.id AND iz.izin = $2)
         ORDER BY u.id, jp.urutan",
    )
    .bind(tingkat)
    .bind(IZIN_SETUJUI)
    .fetch_all(db)
    .await?)
}

async fn cek_referensi(db: &PgPool, m: &KegiatanMasukan) -> Hasil<()> {
    let mut g = Galat::default();
    if let Some(w) = m.penyetuju.wadek_id {
        if !kandidat(db, 2).await?.iter().any(|k| k.id == w) {
            g.tambah(
                "penyetuju.wadek_id",
                "Bukan Wakil Dekan yang dapat menyetujui.",
            );
        }
    }
    if let Some(ku) = m.penyetuju.kaunit_id {
        if !kandidat(db, 3).await?.iter().any(|k| k.id == ku) {
            g.tambah(
                "penyetuju.kaunit_id",
                "Bukan Ketua Unit yang dapat menyetujui.",
            );
        }
    }
    let posisi: Vec<Uuid> = m.panitia.iter().map(|p| p.posisi_id).collect();
    let posisi_ok: Vec<Uuid> =
        sqlx::query_scalar("SELECT id FROM kegiatan.posisi WHERE id = ANY($1) AND aktif")
            .bind(&posisi)
            .fetch_all(db)
            .await?;
    let orang: Vec<Uuid> = m.panitia.iter().map(|p| p.user_id).collect();
    let orang_ok: Vec<Uuid> = sqlx::query_scalar(
        "SELECT id FROM inti.pengguna_publik WHERE id = ANY($1) AND is_active AND COALESCE(nik, '') <> ''",
    )
    .bind(&orang)
    .fetch_all(db)
    .await?;
    for (i, pm) in m.panitia.iter().enumerate() {
        if !posisi_ok.contains(&pm.posisi_id) {
            g.tambah(
                format!("panitia.{i}.posisi_id"),
                "Posisi tidak dikenal atau nonaktif.",
            );
        }
        if !orang_ok.contains(&pm.user_id) {
            g.tambah(
                format!("panitia.{i}.user_id"),
                "Pegawai tidak ditemukan atau nonaktif.",
            );
        }
    }
    g.hasil()
}

async fn simpan_isi(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    m: &KegiatanMasukan,
) -> Hasil<()> {
    sqlx::query("DELETE FROM kegiatan.panitia WHERE kegiatan_id = $1")
        .bind(id)
        .execute(&mut **tx)
        .await?;
    sqlx::query("DELETE FROM kegiatan.rundown WHERE kegiatan_id = $1")
        .bind(id)
        .execute(&mut **tx)
        .await?;
    sqlx::query("DELETE FROM kegiatan.anggaran WHERE kegiatan_id = $1")
        .bind(id)
        .execute(&mut **tx)
        .await?;
    sqlx::query(
        "DELETE FROM kegiatan.penyetuju_kegiatan WHERE kegiatan_id = $1 AND tingkat IN (2, 3)",
    )
    .bind(id)
    .execute(&mut **tx)
    .await?;
    for (i, pm) in m.panitia.iter().enumerate() {
        sqlx::query(
            "INSERT INTO kegiatan.panitia (kegiatan_id, posisi_id, user_id, urutan) VALUES ($1, $2, $3, $4)",
        )
        .bind(id)
        .bind(pm.posisi_id)
        .bind(pm.user_id)
        .bind(i as i32)
        .execute(&mut **tx)
        .await?;
    }
    for (i, r) in m.rundown.iter().enumerate() {
        sqlx::query(
            "INSERT INTO kegiatan.rundown (kegiatan_id, tanggal, jam, kegiatan, keterangan, urutan)
             VALUES ($1, $2, $3, $4, $5, $6)",
        )
        .bind(id)
        .bind(r.tanggal)
        .bind(&r.jam)
        .bind(&r.kegiatan)
        .bind(&r.keterangan)
        .bind(i as i32)
        .execute(&mut **tx)
        .await?;
    }
    for (i, a) in m.anggaran.iter().enumerate() {
        sqlx::query(
            "INSERT INTO kegiatan.anggaran (kegiatan_id, komponen, volume, harga_satuan, jumlah, urutan)
             VALUES ($1, $2, $3, $4, $5, $6)",
        )
        .bind(id)
        .bind(&a.komponen)
        .bind(&a.volume)
        .bind(a.harga_satuan)
        .bind(a.jumlah)
        .bind(i as i32)
        .execute(&mut **tx)
        .await?;
    }
    for (t, uid) in [(2i16, m.penyetuju.wadek_id), (3i16, m.penyetuju.kaunit_id)] {
        if let Some(uid) = uid {
            sqlx::query(
                "INSERT INTO kegiatan.penyetuju_kegiatan (kegiatan_id, tingkat, user_id) VALUES ($1, $2, $3)",
            )
            .bind(id)
            .bind(t)
            .bind(uid)
            .execute(&mut **tx)
            .await?;
        }
    }
    Ok(())
}

async fn kirim_detail(s: &AppState, id: Uuid, p: &Pengguna) -> Hasil<Json<dk::Detail>> {
    let (b, k) = dk::muat_terlihat(&s.db, id, p).await?;
    Ok(Json(dk::detail(&s.db, b, &k, p, waktu::hari_ini()).await?))
}

// ------------------------------------------------------------------
// Buat, ambil, ubah, hapus
// ------------------------------------------------------------------

pub async fn buat(
    State(s): State<AppState>,
    p: Pengguna,
    Masukan(mut m): Masukan<KegiatanMasukan>,
) -> Hasil<(StatusCode, Json<dk::Detail>)> {
    p.wajib(IZIN_AJUKAN)?;
    m.validasi()?;
    cek_referensi(&s.db, &m).await?;
    let mut tx = s.db.begin().await?;
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO kegiatan.kegiatan (nama, tempat, mulai, jam_mulai, selesai, jam_selesai,
            pendahuluan, tujuan, bentuk_kegiatan, penutup, pengaju_id)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11) RETURNING id",
    )
    .bind(&m.nama)
    .bind(&m.tempat)
    .bind(m.mulai)
    .bind(&m.jam_mulai)
    .bind(m.selesai)
    .bind(&m.jam_selesai)
    .bind(&m.pendahuluan)
    .bind(&m.tujuan)
    .bind(&m.bentuk_kegiatan)
    .bind(&m.penutup)
    .bind(p.id)
    .fetch_one(&mut *tx)
    .await?;
    simpan_isi(&mut tx, id, &m).await?;
    tx.commit().await?;
    audit::catat(
        &s.db,
        &p,
        "kegiatan_tor.buat",
        "kegiatan",
        Some(id),
        "Membuat draf TOR",
        json!({}),
    )
    .await;
    Ok((StatusCode::CREATED, kirim_detail(&s, id, &p).await?))
}

pub async fn ambil(
    State(s): State<AppState>,
    p: Pengguna,
    Path(id): Path<Uuid>,
) -> Hasil<Json<dk::Detail>> {
    p.wajib(IZIN_BUKA)?;
    kirim_detail(&s, id, &p).await
}

/// Muat untuk perubahan: pengguna wajib bisa melihat; kembalikan baris & keterlibatan.
async fn muat_untuk_ubah(s: &AppState, id: Uuid, p: &Pengguna) -> Hasil<(Baris, Keterlibatan)> {
    dk::muat_terlihat(&s.db, id, p).await
}

pub async fn ubah(
    State(s): State<AppState>,
    p: Pengguna,
    Path(id): Path<Uuid>,
    Masukan(mut m): Masukan<KegiatanMasukan>,
) -> Hasil<Json<dk::Detail>> {
    p.wajib(IZIN_AJUKAN)?;
    let (_, k) = muat_untuk_ubah(&s, id, &p).await?;
    if !k.pengelola_isi() {
        return Err(ApiError::TanpaIzin);
    }
    let versi = m
        .versi
        .ok_or_else(|| ApiError::validasi("versi", "Wajib diisi."))?;
    m.validasi()?;
    cek_referensi(&s.db, &m).await?;
    let mut tx = s.db.begin().await?;
    let b = dk::muat_kunci(&mut *tx, id).await?;
    dk::cek_versi(&b, versi)?;
    if !dk::isi_tor_bisa_diubah(&b) {
        return Err(ApiError::StatusTidakSesuai(
            "TOR hanya bisa diubah saat masih draf atau sedang direvisi.".into(),
        ));
    }
    // Bila pejabat penyetuju diganti saat revisi, jalur persetujuan dimulai lagi dari awal.
    let lama: Vec<(i16, Uuid)> = sqlx::query_as(
        "SELECT tingkat, user_id FROM kegiatan.penyetuju_kegiatan WHERE kegiatan_id = $1 AND tingkat IN (2, 3)",
    )
    .bind(id)
    .fetch_all(&mut *tx)
    .await?;
    let baru: Vec<(i16, Uuid)> = [(2i16, m.penyetuju.wadek_id), (3i16, m.penyetuju.kaunit_id)]
        .into_iter()
        .filter_map(|(t, u)| u.map(|u| (t, u)))
        .collect();
    let lama_set: BTreeSet<_> = lama.into_iter().collect();
    let baru_set: BTreeSet<_> = baru.into_iter().collect();
    let reset_jalur = lama_set != baru_set;

    sqlx::query(
        "UPDATE kegiatan.kegiatan SET nama = $2, tempat = $3, mulai = $4, jam_mulai = $5, selesai = $6,
            jam_selesai = $7, pendahuluan = $8, tujuan = $9, bentuk_kegiatan = $10, penutup = $11,
            revisi_kembali_ke_tingkat = CASE WHEN $12 THEN NULL ELSE revisi_kembali_ke_tingkat END,
            versi = versi + 1, diperbarui = now()
         WHERE id = $1",
    )
    .bind(id)
    .bind(&m.nama)
    .bind(&m.tempat)
    .bind(m.mulai)
    .bind(&m.jam_mulai)
    .bind(m.selesai)
    .bind(&m.jam_selesai)
    .bind(&m.pendahuluan)
    .bind(&m.tujuan)
    .bind(&m.bentuk_kegiatan)
    .bind(&m.penutup)
    .bind(reset_jalur)
    .execute(&mut *tx)
    .await?;
    simpan_isi(&mut tx, id, &m).await?;
    tx.commit().await?;
    audit::catat(
        &s.db,
        &p,
        "kegiatan_tor.ubah",
        "kegiatan",
        Some(id),
        "Mengubah TOR",
        json!({}),
    )
    .await;
    kirim_detail(&s, id, &p).await
}

#[derive(Deserialize)]
pub struct VersiQuery {
    versi: i32,
}

pub async fn hapus(
    State(s): State<AppState>,
    p: Pengguna,
    Path(id): Path<Uuid>,
    Query(q): Query<VersiQuery>,
) -> Hasil<StatusCode> {
    p.wajib(IZIN_AJUKAN)?;
    let (_, k) = muat_untuk_ubah(&s, id, &p).await?;
    if !k.pengaju {
        return Err(ApiError::TanpaIzin);
    }
    let mut tx = s.db.begin().await?;
    let b = dk::muat_kunci(&mut *tx, id).await?;
    dk::cek_versi(&b, q.versi)?;
    if b.status != DRAF {
        return Err(ApiError::StatusTidakSesuai(
            "Hanya draf yang bisa dihapus. Gunakan pembatalan untuk kegiatan yang sudah diajukan."
                .into(),
        ));
    }
    let berkas: Vec<String> =
        sqlx::query_scalar("SELECT nama_simpan FROM kegiatan.berkas WHERE kegiatan_id = $1")
            .bind(id)
            .fetch_all(&mut *tx)
            .await?;
    sqlx::query("DELETE FROM kegiatan.kegiatan WHERE id = $1")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    for nama in berkas {
        crate::routes::berkas::hapus_berkas_disk(&s, &nama).await;
    }
    audit::catat(
        &s.db,
        &p,
        "kegiatan_tor.hapus",
        "kegiatan",
        Some(id),
        "Menghapus draf TOR",
        json!({}),
    )
    .await;
    Ok(StatusCode::NO_CONTENT)
}

// ------------------------------------------------------------------
// Pengajuan TOR
// ------------------------------------------------------------------

async fn orang_terkait(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
) -> Hasil<(Vec<Uuid>, Vec<Uuid>)> {
    // (pengaju + ketua, seluruh panitia)
    let pengaju_ketua: Vec<Uuid> = sqlx::query_scalar(
        "SELECT pengaju_id FROM kegiatan.kegiatan WHERE id = $1
         UNION
         SELECT pa.user_id FROM kegiatan.panitia pa JOIN kegiatan.posisi po ON po.id = pa.posisi_id
          WHERE pa.kegiatan_id = $1 AND po.sistem",
    )
    .bind(id)
    .fetch_all(&mut **tx)
    .await?;
    let panitia: Vec<Uuid> =
        sqlx::query_scalar("SELECT DISTINCT user_id FROM kegiatan.panitia WHERE kegiatan_id = $1")
            .bind(id)
            .fetch_all(&mut **tx)
            .await?;
    Ok((pengaju_ketua, panitia))
}

async fn penyetuju_tingkat(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    t: i16,
) -> Hasil<Option<Uuid>> {
    Ok(sqlx::query_scalar(
        "SELECT user_id FROM kegiatan.penyetuju_kegiatan WHERE kegiatan_id = $1 AND tingkat = $2",
    )
    .bind(id)
    .bind(t)
    .fetch_optional(&mut **tx)
    .await?)
}

async fn tingkat_terisi(tx: &mut Transaction<'_, Postgres>, id: Uuid) -> Hasil<Vec<i16>> {
    Ok(
        sqlx::query_scalar(
            "SELECT tingkat FROM kegiatan.penyetuju_kegiatan WHERE kegiatan_id = $1",
        )
        .bind(id)
        .fetch_all(&mut **tx)
        .await?,
    )
}

fn tautan(id: Uuid) -> String {
    format!("/dashboard/kegiatan/{id}")
}

pub async fn ajukan(
    State(s): State<AppState>,
    p: Pengguna,
    Path(id): Path<Uuid>,
    Masukan(v): Masukan<VersiMasukan>,
) -> Hasil<Json<dk::Detail>> {
    p.wajib(IZIN_AJUKAN)?;
    let (_, k) = muat_untuk_ubah(&s, id, &p).await?;
    if !k.pengelola_isi() {
        return Err(ApiError::TanpaIzin);
    }
    // Validasi kelengkapan (di luar transaksi, lalu diperiksa ulang versinya di dalam)
    let b0 = dk::muat(&s.db, id).await?;
    if !dk::isi_tor_bisa_diubah(&b0) {
        return Err(ApiError::StatusTidakSesuai(
            "TOR ini tidak dalam status yang bisa diajukan.".into(),
        ));
    }
    let mut g = Galat::default();
    let ketua: Vec<Uuid> = sqlx::query_scalar(
        "SELECT pa.user_id FROM kegiatan.panitia pa JOIN kegiatan.posisi po ON po.id = pa.posisi_id
         WHERE pa.kegiatan_id = $1 AND po.sistem",
    )
    .bind(id)
    .fetch_all(&s.db)
    .await?;
    if ketua.len() != 1 {
        g.tambah("panitia", "Susunan panitia wajib memuat tepat satu Ketua.");
    }
    let panitia: Vec<Uuid> =
        sqlx::query_scalar("SELECT DISTINCT user_id FROM kegiatan.panitia WHERE kegiatan_id = $1")
            .bind(id)
            .fetch_all(&s.db)
            .await?;
    if !panitia.contains(&b0.pengaju_id) && !p.punya(IZIN_KELOLA) {
        g.tambah("panitia", "Pengaju wajib tercantum dalam susunan panitia.");
    }
    let (n_rundown, n_anggaran): (i64, i64) = sqlx::query_as(
        "SELECT (SELECT count(*) FROM kegiatan.rundown WHERE kegiatan_id = $1),
                (SELECT count(*) FROM kegiatan.anggaran WHERE kegiatan_id = $1)",
    )
    .bind(id)
    .fetch_one(&s.db)
    .await?;
    if n_rundown == 0 {
        g.tambah("rundown", "Isi minimal satu baris rundown.");
    }
    if n_anggaran == 0 {
        g.tambah("anggaran", "Isi minimal satu baris rencana anggaran.");
    }
    for (kolom, isi) in [
        ("pendahuluan", &b0.pendahuluan),
        ("tujuan", &b0.tujuan),
        ("bentuk_kegiatan", &b0.bentuk_kegiatan),
        ("penutup", &b0.penutup),
    ] {
        if teks::kosong(isi) {
            g.tambah(kolom, "Wajib diisi sebelum diajukan.");
        }
    }
    let pilihan = dk::penyetuju_kegiatan(&s.db, id).await?;
    let wadek = pilihan.iter().find(|x| x.0 == 2).map(|x| x.1);
    let kaunit = pilihan.iter().find(|x| x.0 == 3).map(|x| x.1);
    match wadek {
        None => g.tambah("penyetuju.wadek_id", "Pilih Wakil Dekan penyetuju."),
        Some(w) => {
            if !kandidat(&s.db, 2).await?.iter().any(|c| c.id == w) {
                g.tambah(
                    "penyetuju.wadek_id",
                    "Wakil Dekan terpilih tidak lagi dapat menyetujui. Pilih ulang.",
                );
            }
        }
    }
    if let Some(ku) = kaunit {
        if !kandidat(&s.db, 3).await?.iter().any(|c| c.id == ku) {
            g.tambah(
                "penyetuju.kaunit_id",
                "Ketua Unit terpilih tidak lagi dapat menyetujui. Pilih ulang.",
            );
        }
    }
    let dekan = kandidat(&s.db, 1).await?.into_iter().next();
    if dekan.is_none() {
        g.tambah(
            "penyetuju.dekan",
            "Dekan penyetuju belum diatur. Hubungi pengelola eKegiatan (Pengaturan → Jenjang penyetuju).",
        );
    }
    g.hasil()?;
    let dekan = dekan.ok_or(ApiError::TidakDitemukan)?;

    // Beban panitia
    let bawaan = beban::batas_bawaan(&s.db).await?;
    let beban = beban::untuk(&s.db, &panitia, Some(id), bawaan).await?;
    let penuh: Vec<_> = beban.iter().filter(|x| x.aktif + 1 > x.batas).collect();
    if !penuh.is_empty() {
        let ids: Vec<Uuid> = penuh.iter().map(|x| x.user_id).collect();
        let peta = dk::peta_orang(&s.db, &ids).await?;
        let daftar: Vec<_> = penuh
            .iter()
            .map(|x| json!({ "user_id": x.user_id, "nama": dk::orang(&peta, x.user_id).nama, "aktif": x.aktif, "batas": x.batas }))
            .collect();
        return Err(ApiError::BebanPenuh(json!({ "pegawai": daftar })));
    }

    let mut tx = s.db.begin().await?;
    let b = dk::muat_kunci(&mut *tx, id).await?;
    dk::cek_versi(&b, v.versi)?;
    if !dk::isi_tor_bisa_diubah(&b) {
        return Err(ApiError::StatusTidakSesuai(
            "TOR ini tidak dalam status yang bisa diajukan.".into(),
        ));
    }
    sqlx::query(
        "INSERT INTO kegiatan.penyetuju_kegiatan (kegiatan_id, tingkat, user_id) VALUES ($1, 1, $2)
         ON CONFLICT (kegiatan_id, tingkat) DO UPDATE SET user_id = EXCLUDED.user_id",
    )
    .bind(id)
    .bind(dekan.id)
    .execute(&mut *tx)
    .await?;
    let terisi = tingkat_terisi(&mut tx, id).await?;
    let pertama = alur::tingkat_pertama(&terisi).unwrap_or(1);
    let tunggu = b
        .revisi_kembali_ke_tingkat
        .filter(|t| terisi.contains(t))
        .unwrap_or(pertama);
    sqlx::query(
        "UPDATE kegiatan.kegiatan SET status = 'menunggu_tor', menunggu_tahap = 'tor', menunggu_tingkat = $2,
            revisi_kembali_ke_tingkat = NULL, versi = versi + 1, diperbarui = now() WHERE id = $1",
    )
    .bind(id)
    .bind(tunggu)
    .execute(&mut *tx)
    .await?;
    sqlx::query(
        "INSERT INTO kegiatan.persetujuan (kegiatan_id, tahap, tingkat, keputusan, oleh_id) VALUES ($1, 'tor', NULL, 'diajukan', $2)",
    )
    .bind(id)
    .bind(p.id)
    .execute(&mut *tx)
    .await?;
    if let Some(penerima) = penyetuju_tingkat(&mut tx, id, tunggu).await? {
        notifikasi::kirim(
            &mut tx,
            &[penerima],
            "persetujuan",
            &format!("Menunggu persetujuan TOR: {}", b.nama),
            &format!(
                "{} mengajukan TOR kegiatan \"{}\" untuk Anda setujui.",
                p.nama, b.nama
            ),
            &tautan(id),
        )
        .await?;
    }
    tx.commit().await?;
    audit::catat(
        &s.db,
        &p,
        "kegiatan_tor.ajukan",
        "kegiatan",
        Some(id),
        "Mengajukan TOR",
        json!({ "tingkat": tunggu }),
    )
    .await;
    kirim_detail(&s, id, &p).await
}

// ------------------------------------------------------------------
// Keputusan persetujuan
// ------------------------------------------------------------------

pub async fn keputusan(
    State(s): State<AppState>,
    p: Pengguna,
    Path(id): Path<Uuid>,
    Masukan(m): Masukan<KeputusanMasukan>,
) -> Hasil<Json<dk::Detail>> {
    p.wajib(IZIN_SETUJUI)?;
    let (_, k) = muat_untuk_ubah(&s, id, &p).await?;
    let tahap = m.tahap.as_str();
    if !matches!(tahap, "tor" | "laporan") {
        return Err(ApiError::validasi("tahap", "Tahap harus tor atau laporan."));
    }
    let kep = m.keputusan.as_str();
    if !matches!(kep, "setujui" | "revisi" | "tolak") {
        return Err(ApiError::validasi(
            "keputusan",
            "Keputusan harus setujui, revisi, atau tolak.",
        ));
    }
    if kep == "tolak" && tahap != "tor" {
        return Err(ApiError::validasi(
            "keputusan",
            "Laporan tidak bisa ditolak; gunakan revisi.",
        ));
    }
    let catatan = m.catatan.trim().chars().take(2000).collect::<String>();
    if kep != "setujui" && catatan.is_empty() {
        return Err(ApiError::validasi(
            "catatan",
            "Catatan wajib diisi untuk revisi atau penolakan.",
        ));
    }

    let mut tx = s.db.begin().await?;
    let b = dk::muat_kunci(&mut *tx, id).await?;
    dk::cek_versi(&b, m.versi)?;
    let status_tunggu = if tahap == "tor" {
        MENUNGGU_TOR
    } else {
        MENUNGGU_LAPORAN
    };
    if b.status != status_tunggu {
        return Err(ApiError::StatusTidakSesuai(
            "Kegiatan tidak sedang menunggu persetujuan tahap ini.".into(),
        ));
    }
    let t = b.menunggu_tingkat.ok_or(ApiError::BukanPenyetuju)?;
    if !k.penyetuju.contains(&t) || penyetuju_tingkat(&mut tx, id, t).await? != Some(p.id) {
        return Err(ApiError::BukanPenyetuju);
    }
    let terisi = tingkat_terisi(&mut tx, id).await?;
    let (pengaju_ketua, panitia) = orang_terkait(&mut tx, id).await?;
    let label = if tahap == "tor" { "TOR" } else { "Laporan" };
    let mut kembali_simpan: Option<&str> = None;

    match kep {
        "setujui" => match alur::berikutnya(t, &terisi) {
            Some(n) => {
                sqlx::query(
                    "UPDATE kegiatan.kegiatan SET menunggu_tingkat = $2, versi = versi + 1, diperbarui = now() WHERE id = $1",
                )
                .bind(id)
                .bind(n)
                .execute(&mut *tx)
                .await?;
                if let Some(penerima) = penyetuju_tingkat(&mut tx, id, n).await? {
                    notifikasi::kirim(
                        &mut tx,
                        &[penerima],
                        "persetujuan",
                        &format!("Menunggu persetujuan {label}: {}", b.nama),
                        &format!("{label} kegiatan \"{}\" telah disetujui {} dan kini menunggu persetujuan Anda.", b.nama, p.nama),
                        &tautan(id),
                    )
                    .await?;
                }
            }
            None => {
                let akhir = if tahap == "tor" { DISETUJUI } else { SELESAI };
                sqlx::query(
                    "UPDATE kegiatan.kegiatan SET status = $2, menunggu_tahap = NULL, menunggu_tingkat = NULL,
                        versi = versi + 1, diperbarui = now() WHERE id = $1",
                )
                .bind(id)
                .bind(akhir)
                .execute(&mut *tx)
                .await?;
                notifikasi::kirim(
                    &mut tx,
                    &pengaju_ketua,
                    "berhasil",
                    &format!("{label} disetujui: {}", b.nama),
                    &format!("{label} kegiatan \"{}\" telah disetujui penuh.", b.nama),
                    &tautan(id),
                )
                .await?;
                if tahap == "tor" {
                    let lain: Vec<Uuid> = panitia
                        .into_iter()
                        .filter(|u| !pengaju_ketua.contains(u))
                        .collect();
                    notifikasi::kirim(
                        &mut tx,
                        &lain,
                        "info",
                        &format!("Anda menjadi panitia: {}", b.nama),
                        &format!(
                            "Kegiatan \"{}\" ({}) telah disetujui. Anda tercantum dalam susunan panitia.",
                            b.nama,
                            waktu::tanggal_panjang(b.mulai)
                        ),
                        &tautan(id),
                    )
                    .await?;
                }
            }
        },
        "revisi" => {
            let ada_bawah = alur::ada_bawah(t, &terisi);
            let kembali = if ada_bawah {
                let kb = m
                    .kembali_ke
                    .as_deref()
                    .and_then(KembaliKe::dari_str)
                    .ok_or_else(|| {
                        ApiError::validasi(
                            "kembali_ke",
                            "Pilih jalur: hanya saya, atau ulang dari pejabat di bawah.",
                        )
                    })?;
                Some(kb)
            } else {
                None
            };
            kembali_simpan = kembali.map(KembaliKe::as_str);
            let tujuan =
                alur::tingkat_setelah_revisi(t, kembali.unwrap_or(KembaliKe::Saya), &terisi);
            let status_revisi = if tahap == "tor" {
                REVISI_TOR
            } else {
                REVISI_LAPORAN
            };
            sqlx::query(
                "UPDATE kegiatan.kegiatan SET status = $2, menunggu_tahap = NULL, menunggu_tingkat = NULL,
                    revisi_kembali_ke_tingkat = $3, versi = versi + 1, diperbarui = now() WHERE id = $1",
            )
            .bind(id)
            .bind(status_revisi)
            .bind(tujuan)
            .execute(&mut *tx)
            .await?;
            notifikasi::kirim(
                &mut tx,
                &pengaju_ketua,
                "peringatan",
                &format!("Perlu revisi {label}: {}", b.nama),
                &format!("{} meminta revisi: {catatan}", p.nama),
                &tautan(id),
            )
            .await?;
        }
        _ => {
            sqlx::query(
                "UPDATE kegiatan.kegiatan SET status = 'ditolak', menunggu_tahap = NULL, menunggu_tingkat = NULL,
                    versi = versi + 1, diperbarui = now() WHERE id = $1",
            )
            .bind(id)
            .execute(&mut *tx)
            .await?;
            notifikasi::kirim(
                &mut tx,
                &pengaju_ketua,
                "galat",
                &format!("TOR ditolak: {}", b.nama),
                &format!("{} menolak TOR: {catatan}", p.nama),
                &tautan(id),
            )
            .await?;
        }
    }
    sqlx::query(
        "INSERT INTO kegiatan.persetujuan (kegiatan_id, tahap, tingkat, keputusan, catatan, kembali_ke, oleh_id)
         VALUES ($1, $2, $3, $4, $5, $6, $7)",
    )
    .bind(id)
    .bind(tahap)
    .bind(t)
    .bind(kep)
    .bind(&catatan)
    .bind(kembali_simpan)
    .bind(p.id)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    let aksi_audit = format!("kegiatan_{tahap}.{kep}");
    audit::catat(
        &s.db,
        &p,
        &aksi_audit,
        "kegiatan",
        Some(id),
        "Keputusan persetujuan",
        json!({ "tingkat": t, "kembali_ke": kembali_simpan }),
    )
    .await;
    kirim_detail(&s, id, &p).await
}

// ------------------------------------------------------------------
// Batal & riwayat
// ------------------------------------------------------------------

pub async fn batalkan(
    State(s): State<AppState>,
    p: Pengguna,
    Path(id): Path<Uuid>,
    Masukan(m): Masukan<BatalMasukan>,
) -> Hasil<Json<dk::Detail>> {
    p.wajib(IZIN_BUKA)?;
    let (_, k) = muat_untuk_ubah(&s, id, &p).await?;
    if !k.pengelola_isi() {
        return Err(ApiError::TanpaIzin);
    }
    let alasan = m.alasan.trim().chars().take(1000).collect::<String>();
    if alasan.is_empty() {
        return Err(ApiError::validasi(
            "alasan",
            "Alasan pembatalan wajib diisi.",
        ));
    }
    let mut tx = s.db.begin().await?;
    let b = dk::muat_kunci(&mut *tx, id).await?;
    dk::cek_versi(&b, m.versi)?;
    if !dk::bisa_dibatalkan(&b, waktu::hari_ini()) {
        return Err(ApiError::StatusTidakSesuai(
            "Kegiatan hanya bisa dibatalkan sebelum berlangsung.".into(),
        ));
    }
    let sudah_diajukan = b.status != DRAF;
    sqlx::query(
        "UPDATE kegiatan.kegiatan SET status = 'dibatalkan', alasan_batal = $2, menunggu_tahap = NULL,
            menunggu_tingkat = NULL, versi = versi + 1, diperbarui = now() WHERE id = $1",
    )
    .bind(id)
    .bind(&alasan)
    .execute(&mut *tx)
    .await?;
    sqlx::query(
        "INSERT INTO kegiatan.persetujuan (kegiatan_id, tahap, keputusan, catatan, oleh_id) VALUES ($1, 'tor', 'dibatalkan', $2, $3)",
    )
    .bind(id)
    .bind(&alasan)
    .bind(p.id)
    .execute(&mut *tx)
    .await?;
    if sudah_diajukan {
        let penyetuju: Vec<Uuid> = sqlx::query_scalar(
            "SELECT user_id FROM kegiatan.penyetuju_kegiatan WHERE kegiatan_id = $1",
        )
        .bind(id)
        .fetch_all(&mut *tx)
        .await?;
        let (_, panitia) = orang_terkait(&mut tx, id).await?;
        let penerima: Vec<Uuid> = penyetuju
            .into_iter()
            .chain(panitia)
            .filter(|u| *u != p.id)
            .collect();
        notifikasi::kirim(
            &mut tx,
            &penerima,
            "peringatan",
            &format!("Kegiatan dibatalkan: {}", b.nama),
            &format!(
                "{} membatalkan kegiatan \"{}\". Alasan: {alasan}",
                p.nama, b.nama
            ),
            &tautan(id),
        )
        .await?;
    }
    tx.commit().await?;
    audit::catat(
        &s.db,
        &p,
        "kegiatan_tor.batalkan",
        "kegiatan",
        Some(id),
        "Membatalkan kegiatan",
        json!({}),
    )
    .await;
    kirim_detail(&s, id, &p).await
}

#[derive(FromRow)]
struct RiwayatBaris {
    id: Uuid,
    tahap: String,
    tingkat: Option<i16>,
    keputusan: String,
    catatan: String,
    kembali_ke: Option<String>,
    oleh_id: Uuid,
    waktu: DateTime<Utc>,
}

pub async fn riwayat(
    State(s): State<AppState>,
    p: Pengguna,
    Path(id): Path<Uuid>,
) -> Hasil<Json<Vec<serde_json::Value>>> {
    p.wajib(IZIN_BUKA)?;
    dk::muat_terlihat(&s.db, id, &p).await?;
    let baris: Vec<RiwayatBaris> = sqlx::query_as(
        "SELECT id, tahap, tingkat, keputusan, catatan, kembali_ke, oleh_id, waktu
         FROM kegiatan.persetujuan WHERE kegiatan_id = $1 ORDER BY waktu, id",
    )
    .bind(id)
    .fetch_all(&s.db)
    .await?;
    let ids: Vec<Uuid> = baris.iter().map(|b| b.oleh_id).collect();
    let peta = dk::peta_orang(&s.db, &ids).await?;
    Ok(Json(
        baris
            .into_iter()
            .map(|b| {
                json!({
                    "id": b.id, "tahap": b.tahap, "tingkat": b.tingkat, "keputusan": b.keputusan,
                    "catatan": b.catatan, "kembali_ke": b.kembali_ke,
                    "oleh": dk::orang(&peta, b.oleh_id), "waktu": b.waktu,
                })
            })
            .collect(),
    ))
}

// ------------------------------------------------------------------
// Laporan
// ------------------------------------------------------------------

pub async fn simpan_laporan(
    State(s): State<AppState>,
    p: Pengguna,
    Path(id): Path<Uuid>,
    Masukan(mut m): Masukan<LaporanMasukan>,
) -> Hasil<Json<dk::Detail>> {
    p.wajib(IZIN_AJUKAN)?;
    let (_, k) = muat_untuk_ubah(&s, id, &p).await?;
    if !k.pengelola_isi() {
        return Err(ApiError::TanpaIzin);
    }
    m.validasi()?;
    let mut tx = s.db.begin().await?;
    let b = dk::muat_kunci(&mut *tx, id).await?;
    dk::cek_versi(&b, m.versi)?;
    if !dk::laporan_bisa_diubah(&b, waktu::hari_ini()) {
        return Err(ApiError::StatusTidakSesuai(
            "Laporan hanya bisa diisi setelah kegiatan disetujui dan sudah berlangsung.".into(),
        ));
    }
    sqlx::query(
        "UPDATE kegiatan.kegiatan SET capaian = $2, evaluasi = $3, penutup_laporan = $4,
            versi = versi + 1, diperbarui = now() WHERE id = $1",
    )
    .bind(id)
    .bind(&m.capaian)
    .bind(&m.evaluasi)
    .bind(&m.penutup_laporan)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    audit::catat(
        &s.db,
        &p,
        "kegiatan_laporan.ubah",
        "kegiatan",
        Some(id),
        "Mengubah laporan",
        json!({}),
    )
    .await;
    kirim_detail(&s, id, &p).await
}

pub async fn ajukan_laporan(
    State(s): State<AppState>,
    p: Pengguna,
    Path(id): Path<Uuid>,
    Masukan(v): Masukan<VersiMasukan>,
) -> Hasil<Json<dk::Detail>> {
    p.wajib(IZIN_AJUKAN)?;
    let (_, k) = muat_untuk_ubah(&s, id, &p).await?;
    if !k.pengelola_isi() {
        return Err(ApiError::TanpaIzin);
    }
    let mut tx = s.db.begin().await?;
    let b = dk::muat_kunci(&mut *tx, id).await?;
    dk::cek_versi(&b, v.versi)?;
    if !dk::laporan_bisa_diubah(&b, waktu::hari_ini()) {
        return Err(ApiError::StatusTidakSesuai(
            "Laporan belum bisa diajukan.".into(),
        ));
    }
    let mut g = Galat::default();
    for (kolom, isi) in [
        ("capaian", &b.capaian),
        ("evaluasi", &b.evaluasi),
        ("penutup_laporan", &b.penutup_laporan),
    ] {
        if teks::kosong(isi) {
            g.tambah(kolom, "Wajib diisi sebelum laporan diajukan.");
        }
    }
    g.hasil()?;
    let terisi = tingkat_terisi(&mut tx, id).await?;
    let pertama = alur::tingkat_pertama(&terisi).unwrap_or(1);
    let tunggu = if b.status == REVISI_LAPORAN {
        b.revisi_kembali_ke_tingkat
            .filter(|t| terisi.contains(t))
            .unwrap_or(pertama)
    } else {
        pertama
    };
    sqlx::query(
        "UPDATE kegiatan.kegiatan SET status = 'menunggu_laporan', menunggu_tahap = 'laporan', menunggu_tingkat = $2,
            revisi_kembali_ke_tingkat = NULL, versi = versi + 1, diperbarui = now() WHERE id = $1",
    )
    .bind(id)
    .bind(tunggu)
    .execute(&mut *tx)
    .await?;
    sqlx::query(
        "INSERT INTO kegiatan.persetujuan (kegiatan_id, tahap, tingkat, keputusan, oleh_id) VALUES ($1, 'laporan', NULL, 'diajukan', $2)",
    )
    .bind(id)
    .bind(p.id)
    .execute(&mut *tx)
    .await?;
    if let Some(penerima) = penyetuju_tingkat(&mut tx, id, tunggu).await? {
        notifikasi::kirim(
            &mut tx,
            &[penerima],
            "persetujuan",
            &format!("Menunggu persetujuan laporan: {}", b.nama),
            &format!(
                "{} mengajukan laporan kegiatan \"{}\" untuk Anda setujui.",
                p.nama, b.nama
            ),
            &tautan(id),
        )
        .await?;
    }
    tx.commit().await?;
    audit::catat(
        &s.db,
        &p,
        "kegiatan_laporan.ajukan",
        "kegiatan",
        Some(id),
        "Mengajukan laporan",
        json!({ "tingkat": tunggu }),
    )
    .await;
    kirim_detail(&s, id, &p).await
}

#[cfg(test)]
mod uji {
    use super::pola_cari;

    #[test]
    fn pola_cari_meloloskan_wildcard() {
        assert_eq!(pola_cari("50%_a"), "%50\\%\\_a%");
    }
}
