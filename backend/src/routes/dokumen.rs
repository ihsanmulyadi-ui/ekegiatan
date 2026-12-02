//! PDF TOR & laporan, dibuat di server dengan Typst.

use crate::auth::{Pengguna, IZIN_BUKA};
use crate::domain::alur::{self, Peristiwa, *};
use crate::domain::kegiatan as dk;
use crate::domain::{pdf, teks, terbilang};
use crate::error::{ApiError, Hasil};
use crate::state::AppState;
use crate::umum::{audit, waktu};
use axum::extract::{Path, Query, State};
use axum::http::header;
use axum::response::{IntoResponse, Response};
use chrono::{DateTime, Utc};
use serde::Deserialize;
use serde_json::{json, Value};
use std::time::Duration;
use uuid::Uuid;

#[derive(Deserialize)]
pub struct DokumenQuery {
    unduh: Option<String>,
}

pub async fn bulan_awal_tahun_ajaran(db: &sqlx::PgPool) -> Hasil<u32> {
    let v: Option<Value> = sqlx::query_scalar(
        "SELECT nilai FROM kegiatan.pengaturan WHERE kunci = 'bulan_awal_tahun_ajaran'",
    )
    .fetch_optional(db)
    .await?;
    Ok(v.and_then(|v| v.as_u64())
        .and_then(|v| u32::try_from(v).ok())
        .filter(|v| (1..=12).contains(v))
        .unwrap_or(9))
}

fn slug(nama: &str) -> String {
    let s: String = nama
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    let s = s
        .split('-')
        .filter(|x| !x.is_empty())
        .collect::<Vec<_>>()
        .join("-");
    s.chars().take(60).collect()
}

fn format_stempel(w: &DateTime<Utc>) -> String {
    let j = w.with_timezone(&chrono_tz::Asia::Jakarta);
    format!(
        "Disetujui elektronik · {}, {} WIB",
        waktu::tanggal_panjang(j.date_naive()),
        j.format("%H.%M")
    )
}

pub async fn pdf(
    State(s): State<AppState>,
    p: Pengguna,
    Path((id, nama)): Path<(Uuid, String)>,
    Query(q): Query<DokumenQuery>,
) -> Hasil<Response> {
    p.wajib(IZIN_BUKA)?;
    let jenis = match nama.as_str() {
        "tor.pdf" => "tor",
        "laporan.pdf" => "laporan",
        _ => return Err(ApiError::TidakDitemukan),
    };
    let (b, _) = dk::muat_terlihat(&s.db, id, &p).await?;
    if jenis == "laporan"
        && !matches!(
            b.status.as_str(),
            MENUNGGU_LAPORAN | REVISI_LAPORAN | SELESAI
        )
    {
        return Err(ApiError::StatusTidakSesuai(
            "Laporan belum diajukan.".into(),
        ));
    }
    let data = susun_data(&s, &b, jenis).await?;
    let hari_ini = waktu::hari_ini();
    let tugas = tokio::task::spawn_blocking(move || pdf::render(&data, hari_ini));
    let hasil = tokio::time::timeout(Duration::from_secs(15), tugas)
        .await
        .map_err(|_| ApiError::TidakTersedia("render PDF melebihi batas waktu".into()))?
        .map_err(ApiError::internal)?
        .map_err(|e| ApiError::Internal(format!("render PDF: {e}")))?;

    let berkas = format!(
        "{}-{}-{}.pdf",
        if jenis == "tor" { "TOR" } else { "Laporan" },
        slug(&b.nama),
        b.mulai
    );
    let disposisi = if q.unduh.is_some() {
        "attachment"
    } else {
        "inline"
    };
    audit::catat(
        &s.db,
        &p,
        "kegiatan_dokumen.unduh",
        "kegiatan",
        Some(id),
        "Membuka dokumen PDF",
        json!({ "jenis": jenis }),
    )
    .await;
    Ok((
        [
            (header::CONTENT_TYPE, "application/pdf".to_string()),
            (
                header::CONTENT_DISPOSITION,
                format!("{disposisi}; filename=\"{berkas}\""),
            ),
        ],
        hasil,
    )
        .into_response())
}

/// (tingkat, keputusan, kembali_ke, waktu)
type RiwayatBaris = (Option<i16>, String, Option<String>, DateTime<Utc>);

/// Susun data dokumen (dipakai juga oleh uji).
pub async fn susun_data(s: &AppState, b: &dk::Baris, jenis: &str) -> Hasil<Value> {
    let db = &s.db;
    let bulan_awal = bulan_awal_tahun_ajaran(db).await?;
    let panitia: Vec<(String, Uuid, bool)> = sqlx::query_as(
        "SELECT po.nama, pa.user_id, po.sistem FROM kegiatan.panitia pa JOIN kegiatan.posisi po ON po.id = pa.posisi_id
         WHERE pa.kegiatan_id = $1 ORDER BY po.urutan, pa.urutan",
    )
    .bind(b.id)
    .fetch_all(db)
    .await?;
    let rundown: Vec<dk::RundownDetail> = sqlx::query_as(
        "SELECT id, tanggal, jam, kegiatan, keterangan FROM kegiatan.rundown WHERE kegiatan_id = $1 ORDER BY urutan",
    )
    .bind(b.id)
    .fetch_all(db)
    .await?;
    let anggaran: Vec<dk::AnggaranDetail> = sqlx::query_as(
        "SELECT id, komponen, volume, harga_satuan, jumlah FROM kegiatan.anggaran WHERE kegiatan_id = $1 ORDER BY urutan",
    )
    .bind(b.id)
    .fetch_all(db)
    .await?;
    let jenis_lampiran = if jenis == "tor" {
        "lampiran_tor"
    } else {
        "lampiran_laporan"
    };
    let lampiran: Vec<String> = sqlx::query_scalar(
        "SELECT nama_asli FROM kegiatan.berkas WHERE kegiatan_id = $1 AND jenis = $2 ORDER BY diunggah",
    )
    .bind(b.id)
    .bind(jenis_lampiran)
    .fetch_all(db)
    .await?;
    let penyetuju = dk::penyetuju_kegiatan(db, b.id).await?;
    let riwayat: Vec<RiwayatBaris> = sqlx::query_as(
        "SELECT tingkat, keputusan, kembali_ke, waktu FROM kegiatan.persetujuan
         WHERE kegiatan_id = $1 AND tahap = $2 ORDER BY waktu, id",
    )
    .bind(b.id)
    .bind(jenis)
    .fetch_all(db)
    .await?;
    let peristiwa: Vec<Peristiwa<DateTime<Utc>>> = riwayat
        .into_iter()
        .map(|(tingkat, keputusan, kembali_ke, waktu)| Peristiwa {
            tingkat,
            keputusan,
            kembali_ke,
            waktu,
        })
        .collect();
    let berlaku = alur::persetujuan_berlaku(&peristiwa);

    let mut ids: Vec<Uuid> = panitia.iter().map(|x| x.1).collect();
    ids.extend(penyetuju.iter().map(|x| x.1));
    ids.push(b.pengaju_id);
    let peta = dk::peta_orang(db, &ids).await?;

    let ketua_id = panitia
        .iter()
        .find(|x| x.2)
        .map(|x| x.1)
        .unwrap_or(b.pengaju_id);
    let ketua = dk::orang(&peta, ketua_id);
    let jabatan_ketua: Option<String> = sqlx::query_scalar(
        "SELECT nama FROM inti.jabatan_pengguna WHERE user_id = $1 ORDER BY urutan LIMIT 1",
    )
    .bind(ketua_id)
    .fetch_optional(db)
    .await?;

    let mut ttd = serde_json::Map::new();
    for kunci in ["kaunit", "wadek", "dekan"] {
        ttd.insert(kunci.into(), Value::Null);
    }
    for (t, uid) in &penyetuju {
        let o = dk::orang(&peta, *uid);
        let jabatan = dk::jabatan_tingkat(db, *uid, *t).await?;
        let jabatan = if *t == 1 {
            format!("{jabatan} Fakultas Kedokteran")
        } else {
            jabatan
        };
        let kunci = match t {
            3 => "kaunit",
            2 => "wadek",
            _ => "dekan",
        };
        ttd.insert(
            kunci.into(),
            json!({
                "jabatan": jabatan,
                "nama": o.nama,
                "nik": o.nik.unwrap_or_default(),
                "status": berlaku.get(t).map(format_stempel).unwrap_or_default(),
            }),
        );
    }
    let kosong =
        json!({ "jabatan": "", "nama": "..............................", "nik": "", "status": "" });
    for kunci in ["wadek", "dekan"] {
        if ttd.get(kunci).is_some_and(Value::is_null) {
            ttd.insert(kunci.into(), kosong.clone());
        }
    }
    ttd.insert(
        "pic".into(),
        json!({ "jabatan": "Ketua Panitia (PIC)", "nama": ketua.nama, "nik": ketua.nik.clone().unwrap_or_default(), "status": "" }),
    );

    // Panitia dikelompokkan per posisi
    let mut susunan: Vec<(String, Vec<String>)> = Vec::new();
    for (posisi, uid, _) in &panitia {
        let nama = dk::orang(&peta, *uid).nama;
        match susunan.iter_mut().find(|x| &x.0 == posisi) {
            Some(x) => x.1.push(nama),
            None => susunan.push((posisi.clone(), vec![nama])),
        }
    }
    let total: i64 = anggaran.iter().map(|a| a.jumlah).sum();
    let hari_tanggal = if b.mulai == b.selesai {
        waktu::hari_tanggal(b.mulai)
    } else {
        format!(
            "{} s.d. {}",
            waktu::hari_tanggal(b.mulai),
            waktu::hari_tanggal(b.selesai)
        )
    };
    let (judul_sampul, judul_isi, judul_dokumen) = if jenis == "tor" {
        (
            json!(["KERANGKA ACUAN KERJA", "TERM OF REFERENCE"]),
            json!(["KERANGKA ACUAN KERJA", "TERM OF REFERENCE"]),
            format!("TOR - {}", b.nama),
        )
    } else {
        (
            json!(["LAPORAN PERTANGGUNGJAWABAN KEGIATAN", "ACTIVITY REPORT"]),
            json!(["LAPORAN PERTANGGUNGJAWABAN KEGIATAN", ""]),
            format!("Laporan - {}", b.nama),
        )
    };
    Ok(json!({
        "jenis": jenis,
        "judul_dokumen": judul_dokumen,
        "judul_sampul": judul_sampul,
        "judul_isi": judul_isi,
        "kode_dokumen": format!("eKegiatan · {} · {}", if jenis == "tor" { "TOR" } else { "Laporan" }, &b.id.to_string()[..8]),
        "nama": b.nama,
        "tahun_ajaran": format!("TAHUN AKADEMIK {}", waktu::tahun_ajaran(b.mulai, bulan_awal)),
        "tanggal_kota": waktu::tanggal_panjang(b.mulai),
        "pic": {
            "nama": ketua.nama,
            "nik": ketua.nik.unwrap_or_else(|| "-".into()),
            "jabatan": jabatan_ketua.unwrap_or_else(|| "-".into()),
        },
        "waktu": {
            "hari_tanggal": hari_tanggal,
            "jam": format!("{} – {} WIB", waktu::jam_titik(&b.jam_mulai), waktu::jam_titik(&b.jam_selesai)),
            "tempat": b.tempat,
            "kata_kerja": if jenis == "tor" { "akan dilaksanakan" } else { "telah dilaksanakan" },
        },
        "pengesahan": Value::Object(ttd),
        "isi": {
            "pendahuluan": teks::ke_blok(&b.pendahuluan),
            "tujuan": teks::ke_blok(&b.tujuan),
            "bentuk_kegiatan": teks::ke_blok(&b.bentuk_kegiatan),
            "penutup": teks::ke_blok(&b.penutup),
        },
        "laporan": {
            "capaian": teks::ke_blok(&b.capaian),
            "evaluasi": teks::ke_blok(&b.evaluasi),
            "penutup_laporan": teks::ke_blok(&b.penutup_laporan),
        },
        "rundown": rundown.iter().map(|r| json!({
            "tanggal": r.tanggal.format("%d-%m-%Y").to_string(),
            "jam": waktu::jam_titik(&r.jam),
            "kegiatan": r.kegiatan,
            "keterangan": r.keterangan,
        })).collect::<Vec<_>>(),
        "panitia": susunan.into_iter().map(|(posisi, nama)| json!({ "posisi": posisi, "nama": nama })).collect::<Vec<_>>(),
        "anggaran": anggaran.iter().enumerate().map(|(i, a)| json!({
            "no": (i + 1).to_string(),
            "komponen": a.komponen,
            "volume": a.volume,
            "harga_satuan": terbilang::format_ribuan(a.harga_satuan),
            "jumlah": terbilang::format_ribuan(a.jumlah),
        })).collect::<Vec<_>>(),
        "total": terbilang::format_ribuan(total),
        "terbilang": terbilang::rupiah(total),
        "lampiran": lampiran,
    }))
}
