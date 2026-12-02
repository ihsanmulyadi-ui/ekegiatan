//! Unggah, unduh, dan hapus berkas (lampiran TOR/laporan, SK panitia).

use crate::auth::{Pengguna, IZIN_AJUKAN, IZIN_BUKA};
use crate::domain::kegiatan as dk;
use crate::error::{ApiError, Hasil};
use crate::state::AppState;
use crate::umum::{audit, waktu};
use axum::extract::{Multipart, Path, State};
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use chrono::Datelike;
use rand::RngCore;
use serde_json::json;
use sha2::{Digest, Sha256};
use uuid::Uuid;

const MAKS_LAMPIRAN_PER_TAHAP: i64 = 10;
const MIME_DIIZINKAN: [&str; 3] = ["application/pdf", "image/jpeg", "image/png"];

pub fn rapikan_nama(nama: &str) -> String {
    let dasar = nama.rsplit(['/', '\\']).next().unwrap_or(nama);
    let bersih: String = dasar
        .chars()
        .filter(|c| !c.is_control() && !matches!(c, '"' | '<' | '>' | ':' | '|' | '?' | '*'))
        .collect();
    let bersih = bersih.trim().trim_start_matches('.').to_string();
    let bersih: String = bersih.chars().take(150).collect();
    if bersih.is_empty() {
        "berkas".into()
    } else {
        bersih
    }
}

fn jalur(s: &AppState, nama_simpan: &str) -> std::path::PathBuf {
    s.config.berkas_root.join(nama_simpan)
}

pub async fn hapus_berkas_disk(s: &AppState, nama_simpan: &str) {
    if let Err(e) = tokio::fs::remove_file(jalur(s, nama_simpan)).await {
        tracing::warn!("gagal menghapus berkas {nama_simpan}: {e}");
    }
}

pub async fn unggah(
    State(s): State<AppState>,
    p: Pengguna,
    Path(id): Path<Uuid>,
    mut mp: Multipart,
) -> Hasil<(StatusCode, Json<serde_json::Value>)> {
    p.wajib(IZIN_AJUKAN)?;
    let (b, k) = dk::muat_terlihat(&s.db, id, &p).await?;
    if !k.pengelola_isi() {
        return Err(ApiError::TanpaIzin);
    }
    let mut jenis: Option<String> = None;
    let mut isi: Option<(String, Vec<u8>)> = None;
    let maks = s.config.berkas_maks_mb * 1024 * 1024;
    while let Some(field) = mp
        .next_field()
        .await
        .map_err(|_| ApiError::validasi("berkas", "Unggahan tidak valid atau terlalu besar."))?
    {
        match field.name().unwrap_or_default() {
            "jenis" => {
                jenis = Some(
                    field
                        .text()
                        .await
                        .map_err(|_| ApiError::validasi("jenis", "Tidak valid."))?,
                );
            }
            "berkas" => {
                let nama = rapikan_nama(field.file_name().unwrap_or("berkas"));
                let data = field
                    .bytes()
                    .await
                    .map_err(|_| ApiError::BerkasTerlaluBesar)?;
                if data.len() > maks {
                    return Err(ApiError::BerkasTerlaluBesar);
                }
                isi = Some((nama, data.to_vec()));
            }
            _ => {}
        }
    }
    let jenis = jenis.ok_or_else(|| ApiError::validasi("jenis", "Wajib diisi."))?;
    let (nama_asli, data) =
        isi.ok_or_else(|| ApiError::validasi("berkas", "Pilih berkas yang akan diunggah."))?;
    if data.is_empty() {
        return Err(ApiError::validasi("berkas", "Berkas kosong."));
    }
    let hari_ini = waktu::hari_ini();
    let boleh = match jenis.as_str() {
        "lampiran_tor" => dk::isi_tor_bisa_diubah(&b),
        "lampiran_laporan" => dk::laporan_bisa_diubah(&b, hari_ini),
        "sk" => dk::sk_bisa_diunggah(&b),
        _ => return Err(ApiError::validasi("jenis", "Jenis berkas tidak dikenal.")),
    };
    if !boleh {
        return Err(ApiError::StatusTidakSesuai(
            "Berkas jenis ini tidak bisa diunggah pada status kegiatan sekarang.".into(),
        ));
    }
    let mime = infer::get(&data).map(|t| t.mime_type()).unwrap_or("");
    if !MIME_DIIZINKAN.contains(&mime) {
        return Err(ApiError::BerkasDitolak(
            "Hanya berkas PDF, JPG, atau PNG yang diizinkan.".into(),
        ));
    }
    if jenis != "sk" {
        let n: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM kegiatan.berkas WHERE kegiatan_id = $1 AND jenis = $2",
        )
        .bind(id)
        .bind(&jenis)
        .fetch_one(&s.db)
        .await?;
        if n >= MAKS_LAMPIRAN_PER_TAHAP {
            return Err(ApiError::validasi(
                "berkas",
                "Maksimal 10 lampiran per tahap.",
            ));
        }
    }
    let mut acak = [0u8; 16];
    rand::thread_rng().fill_bytes(&mut acak);
    let nama_simpan = format!("{}/{}", hari_ini.year(), hex(&acak));
    let tujuan = jalur(&s, &nama_simpan);
    if let Some(induk) = tujuan.parent() {
        tokio::fs::create_dir_all(induk)
            .await
            .map_err(ApiError::internal)?;
    }
    tokio::fs::write(&tujuan, &data)
        .await
        .map_err(ApiError::internal)?;
    let sha = hex(&Sha256::digest(&data));

    let hasil = async {
        let mut tx = s.db.begin().await?;
        let lama: Vec<String> = if jenis == "sk" {
            sqlx::query_scalar(
                "DELETE FROM kegiatan.berkas WHERE kegiatan_id = $1 AND jenis = 'sk' RETURNING nama_simpan",
            )
            .bind(id)
            .fetch_all(&mut *tx)
            .await?
        } else {
            vec![]
        };
        let berkas_id: Uuid = sqlx::query_scalar(
            "INSERT INTO kegiatan.berkas (kegiatan_id, jenis, nama_asli, nama_simpan, mime, ukuran, sha256, pengunggah_id)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8) RETURNING id",
        )
        .bind(id)
        .bind(&jenis)
        .bind(&nama_asli)
        .bind(&nama_simpan)
        .bind(mime)
        .bind(data.len() as i64)
        .bind(&sha)
        .bind(p.id)
        .fetch_one(&mut *tx)
        .await?;
        sqlx::query("UPDATE kegiatan.kegiatan SET diperbarui = now() WHERE id = $1")
            .bind(id)
            .execute(&mut *tx)
            .await?;
        tx.commit().await?;
        Ok::<_, ApiError>((berkas_id, lama))
    }
    .await;
    let (berkas_id, lama) = match hasil {
        Ok(x) => x,
        Err(e) => {
            hapus_berkas_disk(&s, &nama_simpan).await;
            return Err(e);
        }
    };
    for l in lama {
        hapus_berkas_disk(&s, &l).await;
    }
    audit::catat(
        &s.db,
        &p,
        "kegiatan_berkas.unggah",
        "kegiatan_berkas",
        Some(berkas_id),
        "Mengunggah berkas",
        json!({ "jenis": jenis, "kegiatan_id": id }),
    )
    .await;
    Ok((
        StatusCode::CREATED,
        Json(json!({
            "id": berkas_id, "jenis": jenis, "nama_asli": nama_asli, "ukuran": data.len(),
            "mime": mime, "diunggah": chrono::Utc::now(),
        })),
    ))
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

pub async fn unduh(
    State(s): State<AppState>,
    p: Pengguna,
    Path((id, berkas_id)): Path<(Uuid, Uuid)>,
) -> Hasil<Response> {
    p.wajib(IZIN_BUKA)?;
    dk::muat_terlihat(&s.db, id, &p).await?;
    let (nama_asli, nama_simpan, mime): (String, String, String) = sqlx::query_as(
        "SELECT nama_asli, nama_simpan, mime FROM kegiatan.berkas WHERE id = $1 AND kegiatan_id = $2",
    )
    .bind(berkas_id)
    .bind(id)
    .fetch_optional(&s.db)
    .await?
    .ok_or(ApiError::TidakDitemukan)?;
    let data = tokio::fs::read(jalur(&s, &nama_simpan))
        .await
        .map_err(|e| {
            tracing::error!("berkas {nama_simpan} tidak terbaca: {e}");
            ApiError::TidakDitemukan
        })?;
    audit::catat(
        &s.db,
        &p,
        "kegiatan_berkas.unduh",
        "kegiatan_berkas",
        Some(berkas_id),
        "Mengunduh berkas",
        json!({ "kegiatan_id": id }),
    )
    .await;
    let ascii: String = nama_asli
        .chars()
        .map(|c| {
            if c.is_ascii_graphic() || c == ' ' {
                c
            } else {
                '_'
            }
        })
        .collect();
    let disposisi = format!(
        "attachment; filename=\"{}\"; filename*=UTF-8''{}",
        ascii.replace('"', "_"),
        urlenkode(&nama_asli)
    );
    Ok((
        [
            (header::CONTENT_TYPE, mime),
            (header::CONTENT_DISPOSITION, disposisi),
        ],
        data,
    )
        .into_response())
}

fn urlenkode(s: &str) -> String {
    s.bytes()
        .map(|b| {
            if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
                (b as char).to_string()
            } else {
                format!("%{b:02X}")
            }
        })
        .collect()
}

pub async fn hapus(
    State(s): State<AppState>,
    p: Pengguna,
    Path((id, berkas_id)): Path<(Uuid, Uuid)>,
) -> Hasil<StatusCode> {
    p.wajib(IZIN_AJUKAN)?;
    let (b, k) = dk::muat_terlihat(&s.db, id, &p).await?;
    let (jenis, nama_simpan, pengunggah): (String, String, Uuid) = sqlx::query_as(
        "SELECT jenis, nama_simpan, pengunggah_id FROM kegiatan.berkas WHERE id = $1 AND kegiatan_id = $2",
    )
    .bind(berkas_id)
    .bind(id)
    .fetch_optional(&s.db)
    .await?
    .ok_or(ApiError::TidakDitemukan)?;
    if !(k.pengaju || pengunggah == p.id) || !k.pengelola_isi() {
        return Err(ApiError::TanpaIzin);
    }
    let boleh = match jenis.as_str() {
        "lampiran_tor" => dk::isi_tor_bisa_diubah(&b),
        "lampiran_laporan" => dk::laporan_bisa_diubah(&b, waktu::hari_ini()),
        _ => dk::sk_bisa_diunggah(&b),
    };
    if !boleh {
        return Err(ApiError::StatusTidakSesuai(
            "Berkas ini tidak bisa dihapus pada status sekarang.".into(),
        ));
    }
    sqlx::query("DELETE FROM kegiatan.berkas WHERE id = $1")
        .bind(berkas_id)
        .execute(&s.db)
        .await?;
    hapus_berkas_disk(&s, &nama_simpan).await;
    audit::catat(
        &s.db,
        &p,
        "kegiatan_berkas.hapus",
        "kegiatan_berkas",
        Some(berkas_id),
        "Menghapus berkas",
        json!({ "jenis": jenis, "kegiatan_id": id }),
    )
    .await;
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
mod uji {
    use super::rapikan_nama;

    #[test]
    fn nama_berkas_dirapikan() {
        assert_eq!(rapikan_nama("../../etc/passwd"), "passwd");
        assert_eq!(rapikan_nama("C:\\data\\SK \"final\".pdf"), "SK final.pdf");
        assert_eq!(rapikan_nama(".."), "berkas");
    }
}
