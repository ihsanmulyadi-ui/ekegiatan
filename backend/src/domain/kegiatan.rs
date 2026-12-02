//! Model kegiatan: pemuatan, keterlibatan pengguna, aksi yang boleh, dan detail JSON.

use crate::auth::{Pengguna, IZIN_AJUKAN, IZIN_PANTAU, IZIN_SETUJUI};
use crate::domain::alur::{self, *};
use crate::error::{ApiError, Hasil};
use chrono::{DateTime, NaiveDate, Utc};
use serde::Serialize;
use sqlx::{FromRow, PgExecutor, PgPool};
use std::collections::HashMap;
use uuid::Uuid;

pub const KOLOM: &str = "id, versi, status, nama, tempat, mulai, jam_mulai, selesai, jam_selesai,
    pendahuluan, tujuan, bentuk_kegiatan, penutup, capaian, evaluasi, penutup_laporan, pengaju_id,
    menunggu_tahap, menunggu_tingkat, revisi_kembali_ke_tingkat, alasan_batal, dibuat, diperbarui";

#[derive(Debug, Clone, FromRow)]
pub struct Baris {
    pub id: Uuid,
    pub versi: i32,
    pub status: String,
    pub nama: String,
    pub tempat: String,
    pub mulai: NaiveDate,
    pub jam_mulai: String,
    pub selesai: NaiveDate,
    pub jam_selesai: String,
    pub pendahuluan: String,
    pub tujuan: String,
    pub bentuk_kegiatan: String,
    pub penutup: String,
    pub capaian: String,
    pub evaluasi: String,
    pub penutup_laporan: String,
    pub pengaju_id: Uuid,
    pub menunggu_tahap: Option<String>,
    pub menunggu_tingkat: Option<i16>,
    pub revisi_kembali_ke_tingkat: Option<i16>,
    pub alasan_batal: Option<String>,
    pub dibuat: DateTime<Utc>,
    pub diperbarui: DateTime<Utc>,
}

pub async fn muat<'e>(db: impl PgExecutor<'e>, id: Uuid) -> Hasil<Baris> {
    let sql = format!("SELECT {KOLOM} FROM kegiatan.kegiatan WHERE id = $1");
    sqlx::query_as::<_, Baris>(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(db)
        .await?
        .ok_or(ApiError::TidakDitemukan)
}

/// Muat dengan kunci baris (FOR UPDATE) di dalam transaksi.
pub async fn muat_kunci<'e>(db: impl PgExecutor<'e>, id: Uuid) -> Hasil<Baris> {
    let sql = format!("SELECT {KOLOM} FROM kegiatan.kegiatan WHERE id = $1 FOR UPDATE");
    sqlx::query_as::<_, Baris>(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(db)
        .await?
        .ok_or(ApiError::TidakDitemukan)
}

pub fn cek_versi(b: &Baris, versi: i32) -> Hasil<()> {
    if b.versi == versi {
        Ok(())
    } else {
        Err(ApiError::VersiBentrok)
    }
}

#[derive(Debug, Default, Clone)]
pub struct Keterlibatan {
    pub pengaju: bool,
    pub ketua: bool,
    pub panitia: bool,
    pub penyetuju: Vec<i16>,
}

impl Keterlibatan {
    pub fn boleh_lihat(&self, p: &Pengguna) -> bool {
        self.pengaju || self.panitia || !self.penyetuju.is_empty() || p.punya(IZIN_PANTAU)
    }
    pub fn pengelola_isi(&self) -> bool {
        self.pengaju || self.ketua
    }
}

pub async fn keterlibatan(db: &PgPool, b: &Baris, uid: Uuid) -> Hasil<Keterlibatan> {
    let (panitia, ketua): (bool, bool) = sqlx::query_as(
        "SELECT EXISTS(SELECT 1 FROM kegiatan.panitia WHERE kegiatan_id = $1 AND user_id = $2),
                EXISTS(SELECT 1 FROM kegiatan.panitia pa JOIN kegiatan.posisi po ON po.id = pa.posisi_id
                       WHERE pa.kegiatan_id = $1 AND pa.user_id = $2 AND po.sistem)",
    )
    .bind(b.id)
    .bind(uid)
    .fetch_one(db)
    .await?;
    let penyetuju: Vec<i16> = sqlx::query_scalar(
        "SELECT tingkat FROM kegiatan.penyetuju_kegiatan WHERE kegiatan_id = $1 AND user_id = $2",
    )
    .bind(b.id)
    .bind(uid)
    .fetch_all(db)
    .await?;
    Ok(Keterlibatan {
        pengaju: b.pengaju_id == uid,
        ketua,
        panitia,
        penyetuju,
    })
}

/// Muat kegiatan & pastikan pengguna boleh melihatnya (selain itu 404, agar tidak bocor).
pub async fn muat_terlihat(db: &PgPool, id: Uuid, p: &Pengguna) -> Hasil<(Baris, Keterlibatan)> {
    let b = muat(db, id).await?;
    let k = keterlibatan(db, &b, p.id).await?;
    // Draf bersifat pribadi: hanya pengaju & panitianya (bukan penyetuju atau pemantau).
    let boleh = if b.status == DRAF {
        k.pengaju || k.panitia
    } else {
        k.boleh_lihat(p)
    };
    if !boleh {
        return Err(ApiError::TidakDitemukan);
    }
    Ok((b, k))
}

pub fn laporan_bisa_diubah(b: &Baris, hari_ini: NaiveDate) -> bool {
    (b.status == DISETUJUI && hari_ini >= b.selesai) || b.status == REVISI_LAPORAN
}

pub fn isi_tor_bisa_diubah(b: &Baris) -> bool {
    b.status == DRAF || b.status == REVISI_TOR
}

pub fn sk_bisa_diunggah(b: &Baris) -> bool {
    matches!(
        b.status.as_str(),
        DISETUJUI | MENUNGGU_LAPORAN | REVISI_LAPORAN
    )
}

pub fn bisa_dibatalkan(b: &Baris, hari_ini: NaiveDate) -> bool {
    matches!(b.status.as_str(), DRAF | MENUNGGU_TOR | REVISI_TOR)
        || (b.status == DISETUJUI && hari_ini < b.mulai)
}

/// Daftar aksi yang boleh dilakukan pengguna sekarang (backend tetap memeriksa ulang).
pub fn aksi(b: &Baris, k: &Keterlibatan, p: &Pengguna, hari_ini: NaiveDate) -> Vec<&'static str> {
    let mut a = Vec::new();
    let pengisi = k.pengelola_isi() && p.punya(IZIN_AJUKAN);
    if pengisi && isi_tor_bisa_diubah(b) {
        a.extend(["ubah", "ajukan", "unggah_lampiran_tor"]);
    }
    if k.pengaju && b.status == DRAF {
        a.push("hapus");
    }
    if k.pengelola_isi() && bisa_dibatalkan(b, hari_ini) {
        a.push("batalkan");
    }
    let menunggu_saya = matches!(b.status.as_str(), MENUNGGU_TOR | MENUNGGU_LAPORAN)
        && p.punya(IZIN_SETUJUI)
        && b.menunggu_tingkat.is_some_and(|t| k.penyetuju.contains(&t));
    if menunggu_saya {
        a.extend(["setujui", "revisi"]);
        if b.status == MENUNGGU_TOR {
            a.push("tolak");
        }
    }
    if pengisi && laporan_bisa_diubah(b, hari_ini) {
        a.extend(["isi_laporan", "ajukan_laporan", "unggah_lampiran_laporan"]);
    }
    if pengisi && sk_bisa_diunggah(b) {
        a.push("unggah_sk");
    }
    a
}

// ------------------------------------------------------------------
// Nama pengguna & jabatan dari view inti
// ------------------------------------------------------------------

#[derive(Debug, Clone, Serialize)]
pub struct Orang {
    pub id: Uuid,
    pub nama: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nik: Option<String>,
}

pub async fn peta_orang<'e>(db: impl PgExecutor<'e>, ids: &[Uuid]) -> Hasil<HashMap<Uuid, Orang>> {
    let baris: Vec<(Uuid, String, Option<String>)> =
        sqlx::query_as("SELECT id, nama, nik FROM inti.pengguna_publik WHERE id = ANY($1)")
            .bind(ids)
            .fetch_all(db)
            .await?;
    Ok(baris
        .into_iter()
        .map(|(id, nama, nik)| (id, Orang { id, nama, nik }))
        .collect())
}

pub fn orang(peta: &HashMap<Uuid, Orang>, id: Uuid) -> Orang {
    peta.get(&id).cloned().unwrap_or(Orang {
        id,
        nama: "(pengguna tidak ditemukan)".into(),
        nik: None,
    })
}

/// Nama jabatan pengguna untuk tingkat tertentu (berdasarkan jenjang_penyetuju).
pub async fn jabatan_tingkat(db: &PgPool, uid: Uuid, tingkat: i16) -> Hasil<String> {
    let nama: Option<String> = sqlx::query_scalar(
        "SELECT jp.nama FROM inti.jabatan_pengguna jp
         JOIN kegiatan.jenjang_penyetuju j ON j.kode_jabatan = jp.kode
         WHERE jp.user_id = $1 AND j.tingkat = $2
         ORDER BY jp.urutan LIMIT 1",
    )
    .bind(uid)
    .bind(tingkat)
    .fetch_optional(db)
    .await?;
    Ok(nama.unwrap_or_else(|| alur::nama_tingkat(tingkat).to_string()))
}

// ------------------------------------------------------------------
// Detail
// ------------------------------------------------------------------

#[derive(Serialize)]
pub struct PosisiRingkas {
    pub id: Uuid,
    pub nama: String,
    pub urutan: i32,
}

#[derive(Serialize)]
pub struct PanitiaDetail {
    pub posisi: PosisiRingkas,
    pub user: Orang,
}

#[derive(Serialize, FromRow)]
pub struct RundownDetail {
    pub id: Uuid,
    pub tanggal: NaiveDate,
    pub jam: String,
    pub kegiatan: String,
    pub keterangan: String,
}

#[derive(Serialize, FromRow)]
pub struct AnggaranDetail {
    pub id: Uuid,
    pub komponen: String,
    pub volume: String,
    pub harga_satuan: i64,
    pub jumlah: i64,
}

#[derive(Serialize)]
pub struct PenyetujuDetail {
    pub tingkat: i16,
    pub user: Orang,
    pub jabatan: String,
}

#[derive(Serialize, FromRow)]
pub struct BerkasBaris {
    pub id: Uuid,
    pub jenis: String,
    pub nama_asli: String,
    pub ukuran: i64,
    pub mime: String,
    pub diunggah: DateTime<Utc>,
    #[serde(skip)]
    pub pengunggah_id: Uuid,
}

#[derive(Serialize)]
pub struct BerkasDetail {
    #[serde(flatten)]
    pub berkas: BerkasBaris,
    pub pengunggah: Orang,
}

#[derive(Serialize)]
pub struct Menunggu {
    pub tahap: String,
    pub tingkat: i16,
    pub penyetuju: Option<Orang>,
}

#[derive(Serialize)]
pub struct RevisiInfo {
    pub oleh: Orang,
    pub tingkat: Option<i16>,
    pub catatan: String,
    pub kembali_ke: Option<String>,
    pub tahap: String,
}

#[derive(Serialize)]
pub struct Laporan {
    pub capaian: String,
    pub evaluasi: String,
    pub penutup_laporan: String,
}

#[derive(Serialize)]
pub struct Detail {
    pub id: Uuid,
    pub versi: i32,
    pub status: String,
    pub fase: Option<&'static str>,
    pub nama: String,
    pub tempat: String,
    pub mulai: NaiveDate,
    pub jam_mulai: String,
    pub selesai: NaiveDate,
    pub jam_selesai: String,
    pub pendahuluan: String,
    pub tujuan: String,
    pub bentuk_kegiatan: String,
    pub penutup: String,
    pub pengaju: Orang,
    pub penyetuju: Vec<PenyetujuDetail>,
    pub menunggu: Option<Menunggu>,
    pub revisi: Option<RevisiInfo>,
    pub alasan_batal: Option<String>,
    pub panitia: Vec<PanitiaDetail>,
    pub rundown: Vec<RundownDetail>,
    pub anggaran: Vec<AnggaranDetail>,
    pub total_anggaran: i64,
    pub laporan: Laporan,
    pub berkas: Vec<BerkasDetail>,
    pub aksi: Vec<&'static str>,
    pub dibuat: DateTime<Utc>,
    pub diperbarui: DateTime<Utc>,
}

/// (oleh, tingkat, catatan, kembali_ke, tahap)
type RevisiBaris = (Uuid, Option<i16>, String, Option<String>, String);

pub async fn penyetuju_kegiatan(db: &PgPool, id: Uuid) -> Hasil<Vec<(i16, Uuid)>> {
    Ok(sqlx::query_as(
        "SELECT tingkat, user_id FROM kegiatan.penyetuju_kegiatan WHERE kegiatan_id = $1 ORDER BY tingkat DESC",
    )
    .bind(id)
    .fetch_all(db)
    .await?)
}

pub async fn detail(
    db: &PgPool,
    b: Baris,
    k: &Keterlibatan,
    p: &Pengguna,
    hari_ini: NaiveDate,
) -> Hasil<Detail> {
    let panitia: Vec<(Uuid, String, i32, Uuid)> = sqlx::query_as(
        "SELECT po.id, po.nama, po.urutan, pa.user_id FROM kegiatan.panitia pa
         JOIN kegiatan.posisi po ON po.id = pa.posisi_id
         WHERE pa.kegiatan_id = $1 ORDER BY po.urutan, pa.urutan",
    )
    .bind(b.id)
    .fetch_all(db)
    .await?;
    let rundown: Vec<RundownDetail> = sqlx::query_as(
        "SELECT id, tanggal, jam, kegiatan, keterangan FROM kegiatan.rundown WHERE kegiatan_id = $1 ORDER BY urutan",
    )
    .bind(b.id)
    .fetch_all(db)
    .await?;
    let anggaran: Vec<AnggaranDetail> = sqlx::query_as(
        "SELECT id, komponen, volume, harga_satuan, jumlah FROM kegiatan.anggaran WHERE kegiatan_id = $1 ORDER BY urutan",
    )
    .bind(b.id)
    .fetch_all(db)
    .await?;
    let berkas: Vec<BerkasBaris> = sqlx::query_as(
        "SELECT id, jenis, nama_asli, ukuran, mime, diunggah, pengunggah_id FROM kegiatan.berkas
         WHERE kegiatan_id = $1 ORDER BY diunggah",
    )
    .bind(b.id)
    .fetch_all(db)
    .await?;
    let penyetuju = penyetuju_kegiatan(db, b.id).await?;
    let revisi_terakhir: Option<RevisiBaris> =
        if b.status == REVISI_TOR || b.status == REVISI_LAPORAN {
            sqlx::query_as(
                "SELECT oleh_id, tingkat, catatan, kembali_ke, tahap FROM kegiatan.persetujuan
                 WHERE kegiatan_id = $1 AND keputusan = 'revisi' ORDER BY waktu DESC LIMIT 1",
            )
            .bind(b.id)
            .fetch_optional(db)
            .await?
        } else {
            None
        };

    let mut ids: Vec<Uuid> = vec![b.pengaju_id];
    ids.extend(panitia.iter().map(|x| x.3));
    ids.extend(penyetuju.iter().map(|x| x.1));
    ids.extend(berkas.iter().map(|x| x.pengunggah_id));
    if let Some(r) = &revisi_terakhir {
        ids.push(r.0);
    }
    let peta = peta_orang(db, &ids).await?;

    let mut penyetuju_detail = Vec::new();
    for (t, uid) in &penyetuju {
        penyetuju_detail.push(PenyetujuDetail {
            tingkat: *t,
            user: orang(&peta, *uid),
            jabatan: jabatan_tingkat(db, *uid, *t).await?,
        });
    }
    let menunggu = match (&b.menunggu_tahap, b.menunggu_tingkat) {
        (Some(tahap), Some(t)) => Some(Menunggu {
            tahap: tahap.clone(),
            tingkat: t,
            penyetuju: penyetuju
                .iter()
                .find(|x| x.0 == t)
                .map(|x| orang(&peta, x.1)),
        }),
        _ => None,
    };
    let total_anggaran = anggaran.iter().map(|a| a.jumlah).sum();
    let aksi = aksi(&b, k, p, hari_ini);
    Ok(Detail {
        id: b.id,
        versi: b.versi,
        fase: alur::fase(&b.status, b.mulai, b.selesai, hari_ini),
        status: b.status,
        nama: b.nama,
        tempat: b.tempat,
        mulai: b.mulai,
        jam_mulai: b.jam_mulai,
        selesai: b.selesai,
        jam_selesai: b.jam_selesai,
        pendahuluan: b.pendahuluan,
        tujuan: b.tujuan,
        bentuk_kegiatan: b.bentuk_kegiatan,
        penutup: b.penutup,
        pengaju: orang(&peta, b.pengaju_id),
        penyetuju: penyetuju_detail,
        menunggu,
        revisi: revisi_terakhir.map(|r| RevisiInfo {
            oleh: orang(&peta, r.0),
            tingkat: r.1,
            catatan: r.2,
            kembali_ke: r.3,
            tahap: r.4,
        }),
        alasan_batal: b.alasan_batal,
        panitia: panitia
            .into_iter()
            .map(|(pid, pnama, urutan, uid)| PanitiaDetail {
                posisi: PosisiRingkas {
                    id: pid,
                    nama: pnama,
                    urutan,
                },
                user: orang(&peta, uid),
            })
            .collect(),
        rundown,
        anggaran,
        total_anggaran,
        laporan: Laporan {
            capaian: b.capaian,
            evaluasi: b.evaluasi,
            penutup_laporan: b.penutup_laporan,
        },
        berkas: berkas
            .into_iter()
            .map(|x| {
                let pengunggah = orang(&peta, x.pengunggah_id);
                BerkasDetail {
                    berkas: x,
                    pengunggah,
                }
            })
            .collect(),
        aksi,
        dibuat: b.dibuat,
        diperbarui: b.diperbarui,
    })
}
