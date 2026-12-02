# Kontrak API — eKegiatan (`/kegiatan`)

> Status: **v3 — disetujui & diimplementasikan** (2 Des 2026). Mengacu pada `docs/PRD.md`.

## 0. Konvensi umum

- Basis: frontend memanggil `/kegiatan/api/...` (same-origin). Next.js me-rewrite ke backend `/api/...`. Daftar di bawah ditulis relatif terhadap backend.
- Auth: cookie `fkapps_akses` (JWT EdDSA dari inti), cadangan `Authorization: Bearer`. Semua rute kecuali `/health` dan `/api/health` wajib token valid.
- Format tanggal `YYYY-MM-DD`, jam `HH:MM` (Asia/Jakarta), cap waktu ISO-8601 dengan offset. Uang dalam **rupiah, bilangan bulat** (`i64`). ID berupa UUID.
- Paginasi: `?halaman=1&per_halaman=20` (maks 100). Respons `{ "data": [...], "total": 0, "halaman": 1, "per_halaman": 20 }`.
- **Konkurensi optimistis**: objek kegiatan punya `versi` (bilangan bulat). Setiap perubahan wajib mengirim `versi` terakhir; bila berbeda → `409 VERSI_BENTROK`.
- Teks kaya (`pendahuluan`, `tujuan`, `bentuk_kegiatan`, `penutup`, `capaian`, `evaluasi`, `penutup_laporan`) berupa HTML yang **disanitasi backend** (daftar putih: `p, br, strong, em, u, ol, ul, li`; atribut dibuang), maks 20.000 karakter per kolom.

### Galat

```json
{ "error": "Pesan dalam Bahasa Indonesia", "kode": "KODE_OPSIONAL", "details": { } }
```

| HTTP | `kode` | Kapan |
|---|---|---|
| 401 | `TIDAK_MASUK` | Token tidak ada, kedaluwarsa, atau tidak valid |
| 403 | `TANPA_IZIN` | Izin di klaim tidak cukup |
| 403 | `BUKAN_PIHAK` | Bukan pengaju/ketua/panitia/penyetuju kegiatan ini (untuk menghindari kebocoran informasi, gunakan 404 pada rute baca) |
| 403 | `BUKAN_PENYETUJU` | Bukan penyetuju yang sedang ditunggu |
| 404 | `TIDAK_DITEMUKAN` | Objek tidak ada atau tidak boleh dilihat |
| 409 | `STATUS_TIDAK_SESUAI` | Aksi tidak berlaku untuk status sekarang |
| 409 | `VERSI_BENTROK` | `versi` usang |
| 413 | `BERKAS_TERLALU_BESAR` | Unggahan melebihi batas |
| 422 | `VALIDASI` | `details` = `{ "<kolom>": "<pesan>" }` |
| 422 | `BEBAN_PENUH` | `details` = `{ "pegawai": [{ "user_id", "nama", "aktif", "batas" }] }` |
| 422 | `BERKAS_DITOLAK` | Jenis berkas (magic bytes) tidak diizinkan |

---

## 1. Sistem (wajib fk-apps)

| Metode & jalur | Izin | Keterangan |
|---|---|---|
| `GET /health`, `GET /api/health` | – | `{ "status": "ok", "versi": "0.1.0", "db": "ok" }`; 503 bila DB mati |
| `GET /api/auth/me` | token | Profil + izin modul |
| `GET /api/menus` | token | Menu `inti.menus` `modul='kegiatan'` disaring izin |
| `GET /api/notifications` | token | Notifikasi modul ini milik pengguna |
| `POST /api/notifications/{id}/baca` | token | |
| `POST /api/notifications/baca-semua` | token | |
| `DELETE /api/notifications/{id}` | token | |

`GET /api/auth/me` →
```json
{
  "id": "uuid", "nik": "D130593", "username": "…", "nama": "…",
  "jabatan": [{ "kode": "wadek1", "nama": "Wakil Dekan I" }],
  "izin": ["kegiatan:buka", "kegiatan:ajukan"],
  "menyamar": false
}
```

## 2. Kegiatan

### 2.1 Daftar
`GET /api/kegiatan?cakupan=terlibat|saya|perlu_persetujuan|semua&status=&fase=&q=&dari=&sampai=&halaman=&per_halaman=`
- Izin: `kegiatan:buka`. Cakupan `semua` hanya untuk pemegang `kegiatan:pantau` (selain itu 403).
- `terlibat` (bawaan) = pengaju/panitia, atau penyetuju (selain draf); `saya` = sebagai pengaju/panitia; `perlu_persetujuan` = sedang menunggu keputusan saya.
- Draf hanya terlihat oleh pengaju dan panitianya, bahkan untuk pemegang `kegiatan:pantau`.

Item:
```json
{
  "id": "uuid", "nama": "Pelatihan Penguji OSCE", "tempat": "Skills Lab Lt. 3",
  "mulai": "2026-12-10", "jam_mulai": "08:00", "selesai": "2026-12-10", "jam_selesai": "15:00",
  "status": "menunggu_tor", "fase": null,
  "menunggu": { "tahap": "tor", "tingkat": 3, "penyetuju": { "id": "uuid", "nama": "…" } },
  "ketua": { "id": "uuid", "nama": "…" },
  "pengaju": { "id": "uuid", "nama": "…" },
  "sk_ada": false, "diperbarui": "2026-11-28T09:00:00+07:00"
}
```
`status` ∈ `draf, menunggu_tor, revisi_tor, ditolak, disetujui, menunggu_laporan, revisi_laporan, selesai, dibatalkan`.
`fase` (hanya saat `disetujui`) ∈ `akan_berlangsung, berlangsung, perlu_laporan`.
`tingkat`: 3 = Ketua Unit, 2 = Wakil Dekan, 1 = Dekan.

### 2.2 Buat draf
`POST /api/kegiatan` — izin `kegiatan:ajukan` → `201` + objek detail (§2.3).

Body:
```json
{
  "nama": "…", "tempat": "…",
  "mulai": "2026-12-10", "jam_mulai": "08:00", "selesai": "2026-12-10", "jam_selesai": "15:00",
  "pendahuluan": "<p>…</p>", "tujuan": "<ol><li>…</li></ol>",
  "bentuk_kegiatan": "<p>…</p>", "penutup": "<p>…</p>",
  "penyetuju": { "wadek_id": "uuid", "kaunit_id": "uuid | null" },
  "panitia": [{ "posisi_id": "uuid", "user_id": "uuid" }],
  "rundown": [{ "tanggal": "2026-12-10", "jam": "08:00", "kegiatan": "Registrasi", "keterangan": "" }],
  "anggaran": [{ "komponen": "Konsumsi", "volume": "30 orang", "harga_satuan": 75000, "jumlah": 2250000 }]
}
```
Validasi saat simpan draf: kolom wajib `nama, tempat, mulai, selesai` diisi; `selesai ≥ mulai`; angka ≥ 0; panjang teks; `wadek_id` harus berjenjang tingkat 2 dan `kaunit_id` tingkat 3 (bila diisi). Validasi panitia/beban dilakukan saat **ajukan**.

### 2.3 Detail
`GET /api/kegiatan/{id}` — izin `kegiatan:buka` + aturan objek (atau `kegiatan:pantau`).
```json
{
  "id": "uuid", "versi": 3, "status": "disetujui", "fase": "akan_berlangsung",
  "nama": "…", "tempat": "…", "mulai": "…", "jam_mulai": "…", "selesai": "…", "jam_selesai": "…",
  "pendahuluan": "…", "tujuan": "…", "bentuk_kegiatan": "…", "penutup": "…",
  "pengaju": { "id": "uuid", "nama": "…" },
  "penyetuju": [
    { "tingkat": 3, "user": { "id": "uuid", "nama": "…", "jabatan": "Ketua Unit MEU" } },
    { "tingkat": 2, "user": { "id": "uuid", "nama": "…", "jabatan": "Wakil Dekan I" } },
    { "tingkat": 1, "user": { "id": "uuid", "nama": "…", "jabatan": "Dekan" } }
  ],
  "menunggu": null,
  "panitia": [{ "posisi": { "id": "uuid", "nama": "Ketua", "urutan": 1 }, "user": { "id": "uuid", "nama": "…", "nik": "…" } }],
  "rundown": [ { "id": "uuid", "tanggal": "…", "jam": "…", "kegiatan": "…", "keterangan": "…" } ],
  "anggaran": [ { "id": "uuid", "komponen": "…", "volume": "…", "harga_satuan": 0, "jumlah": 0 } ],
  "total_anggaran": 5750000,
  "laporan": { "capaian": "…", "evaluasi": "…", "penutup_laporan": "…" },
  "berkas": [ { "id": "uuid", "jenis": "lampiran_tor", "nama_asli": "…", "ukuran": 0, "mime": "application/pdf", "diunggah": "…", "pengunggah": { "id": "uuid", "nama": "…" } } ],
  "aksi": ["ubah", "ajukan", "unggah_lampiran_tor", "hapus", "batalkan", "setujui", "revisi", "tolak",
           "isi_laporan", "ajukan_laporan", "unggah_lampiran_laporan", "unggah_sk"]
}
```
`aksi` = aksi yang **boleh** dilakukan pengguna saat ini. Frontend hanya menampilkan tombol yang tercantum, sedangkan backend tetap memeriksa ulang setiap aksi.

### 2.4 Ubah
`PUT /api/kegiatan/{id}` — body seperti §2.2 ditambah `"versi"`. Hanya untuk pengaju/ketua saat status `draf` atau `revisi_tor`; selain itu `409 STATUS_TIDAK_SESUAI`. Panitia, rundown, dan anggaran diganti utuh.

### 2.5 Hapus
`DELETE /api/kegiatan/{id}?versi=3` — hanya untuk pengaju saat `draf` → `204`.

### 2.6 Ajukan TOR
`POST /api/kegiatan/{id}/ajukan` body `{ "versi": 3 }` — pengaju/ketua, dari status `draf` atau `revisi_tor`.

Validasi:
- tepat satu panitia berposisi Ketua;
- pengaju ada di panitia (kecuali pemegang `kegiatan:kelola`);
- minimal satu baris rundown dan satu baris anggaran;
- Wakil Dekan terisi, dan Dekan aktif ditemukan;
- **beban** setiap panitia < batas → bila tidak, `422 BEBAN_PENUH`.

Hasil: status `menunggu_tor`. `menunggu` = tingkat pertama (3 bila ada Kaunit, bila tidak 2), **kecuali** pengajuan ulang setelah revisi dengan `kembali_ke = "saya"`, yang langsung menunggu tingkat pemberi revisi. Lalu notifikasi dikirim ke penyetuju tersebut. Respons `200` + detail.

### 2.7 Keputusan persetujuan
`POST /api/kegiatan/{id}/keputusan` — izin `kegiatan:setujui` + harus penyetuju yang sedang ditunggu.
```json
{ "tahap": "tor", "keputusan": "revisi", "catatan": "Lengkapi RAB", "kembali_ke": "saya", "versi": 4 }
```
- `tahap` ∈ `tor, laporan` (harus cocok dengan status `menunggu_tor` / `menunggu_laporan`).
- `keputusan` ∈ `setujui, revisi, tolak`; `catatan` wajib untuk `revisi`/`tolak` (maks 2.000 karakter).
- `setujui`: naik ke tingkat berikutnya. Bila tingkat 1 (Dekan) → `disetujui` (untuk TOR) atau `selesai` (untuk laporan).
- `revisi`: → `revisi_tor` / `revisi_laporan`. Kolom `kembali_ke` **wajib** bila ada pejabat di
  bawah pemberi revisi, dan diabaikan bila tidak ada:
  - `"saya"`: pengajuan ulang langsung menunggu pejabat ini (tingkat yang sama). Persetujuan
    tingkat di bawahnya tetap berlaku.
  - `"bawah"`: pengajuan ulang dimulai lagi dari tingkat pertama (3 bila ada Kaunit, bila tidak 2).

  Nilai ini disimpan di kegiatan (`revisi_kembali_ke_tingkat`) dan dipakai oleh `ajukan` /
  `laporan/ajukan` berikutnya. Detail kegiatan menampilkannya sebagai
  `"revisi": { "oleh": {…}, "tingkat": 2, "catatan": "…", "kembali_ke": "saya" }`.
- `tolak` (hanya tahap TOR): → `ditolak`.
- Ditulis ke tabel `persetujuan` (append-only) dan notifikasi dalam transaksi yang sama; audit dicatat setelah commit.

### 2.8 Batalkan
`POST /api/kegiatan/{id}/batalkan` body `{ "alasan": "…", "versi": 4 }` — pengaju/ketua; dari `draf`, `menunggu_tor`, `revisi_tor`, atau `disetujui` sebelum tanggal mulai → `dibatalkan`.

### 2.9 Riwayat
`GET /api/kegiatan/{id}/riwayat` →
```json
[{ "id": "uuid", "tahap": "tor", "tingkat": 2, "keputusan": "setujui", "catatan": "", "oleh": { "id": "uuid", "nama": "…" }, "waktu": "…" },
 { "id": "uuid", "tahap": "tor", "tingkat": null, "keputusan": "diajukan", "catatan": "", "oleh": { … }, "waktu": "…" }]
```
`keputusan` juga mencakup `diajukan`, `dibatalkan`.

## 3. Laporan

| Metode & jalur | Izin & syarat |
|---|---|
| `PUT /api/kegiatan/{id}/laporan` body `{ "capaian", "evaluasi", "penutup_laporan", "versi" }` | `ajukan` + pengaju/ketua; status `disetujui` (fase `perlu_laporan`) atau `revisi_laporan` |
| `POST /api/kegiatan/{id}/laporan/ajukan` body `{ "versi" }` | sama; ketiga kolom wajib terisi → `menunggu_laporan`. Menunggu tingkat pertama, atau tingkat pemberi revisi bila revisi sebelumnya `kembali_ke = "saya"` (§2.7) |

## 4. Berkas

| Metode & jalur | Izin & syarat |
|---|---|
| `POST /api/kegiatan/{id}/berkas` (multipart: `jenis`, `berkas`) | `ajukan` + pengaju/ketua. `lampiran_tor`: status draf/revisi_tor. `lampiran_laporan`: saat laporan bisa diubah. `sk`: status `disetujui` atau sesudahnya, satu berkas (unggah ulang menggantikan yang lama) |
| `GET /api/kegiatan/{id}/berkas/{berkas_id}` | pihak yang boleh melihat kegiatan. Respons berkas biner, `Content-Disposition: attachment`, `Content-Type` dari DB |
| `DELETE /api/kegiatan/{id}/berkas/{berkas_id}` | pengunggah atau pengaju, selama tahapnya masih bisa diubah → `204` |

Batas: 10 MB per berkas (batas body khusus rute ini), maksimal 10 lampiran per tahap. Jenis berkas dicek dari magic bytes (`infer`): PDF, JPEG, PNG. Berkas disimpan di `KEGIATAN_BERKAS_ROOT/<tahun>/<uuid acak>` tanpa ekstensi asli. Nama asli disimpan di DB dan disaring dari karakter berbahaya.

Respons unggah `201`:
```json
{ "id": "uuid", "jenis": "sk", "nama_asli": "SK Panitia.pdf", "ukuran": 182733, "mime": "application/pdf", "diunggah": "…" }
```

## 5. Dokumen PDF (dibuat di server)

`GET /api/kegiatan/{id}/dokumen/tor.pdf` dan `GET /api/kegiatan/{id}/dokumen/laporan.pdf`
- Izin: aturan lihat kegiatan. `laporan.pdf` hanya tersedia bila laporan sudah diajukan (bila belum → `409 STATUS_TIDAK_SESUAI`).
- Query `?unduh=1` → `Content-Disposition: attachment; filename="TOR-<slug-nama>-<tanggal>.pdf"`. Tanpa `unduh`, nilainya `inline` (untuk pratinjau di browser).
- `Content-Type: application/pdf`, `Cache-Control: private, no-store`.
- PDF disusun **di dalam biner backend** dengan Typst sebagai pustaka Rust. Templat `.typ`, font (mis. Liberation Serif/Sans, lisensi OFL), dan logo FK Unisba ikut tertanam di biner (`include_bytes!`). Tidak ada Chromium, proses luar, maupun berkas sementara.
- Isi TOR: kop + logo, judul, tahun ajaran (dari tanggal **mulai** kegiatan), identitas kegiatan (hari/tanggal berbahasa Indonesia, jam `08.00`), pendahuluan, tujuan, bentuk kegiatan, susunan panitia (posisi + nama, digabung bila satu posisi lebih dari satu orang), rundown, RAB dengan total dan **terbilang**, penutup, dan lembar pengesahan (ketua panitia + setiap penyetuju beserta status/tanggal persetujuannya).
- Isi laporan: identitas kegiatan, capaian, evaluasi & tindak lanjut, penutup laporan, daftar lampiran, dan lembar pengesahan laporan.
- Teks kaya (HTML yang sudah disanitasi) dikonversi ke markup Typst di backend; hanya tag dari daftar putih (§0) yang dikenali, sisanya dijadikan teks biasa.
- Fungsi terbilang & tahun ajaran diuji unit. Pembuatan satu PDF ditargetkan < 2 detik, dengan batas waktu 15 detik (melebihi → 503 dengan pesan umum, detail ke log).

## 6. Referensi

| Metode & jalur | Izin | Keterangan |
|---|---|---|
| `GET /api/referensi/pegawai?q=&per_halaman=20` | `ajukan` | Pegawai aktif dari `inti.pengguna_publik` (NIK tidak kosong, `is_active`). Item `{ id, nama, nik, aktif_kegiatan, batas }` |
| `GET /api/referensi/penyetuju` | `ajukan` | `{ "dekan": {id,nama,jabatan} \| null, "wadek": [...], "kaunit": [...] }` dari `jabatan_pengguna` ⨝ `jenjang_penyetuju`, hanya pengguna dengan izin `kegiatan:setujui` |
| `GET /api/referensi/posisi` | `buka` | `[ { id, nama, urutan, aktif } ]` |

## 7. Dasbor & pemantauan

| Metode & jalur | Izin | Respons |
|---|---|---|
| `GET /api/dasbor/ringkasan` | `buka` | `{ "per_status": { "menunggu_tor": 2, … }, "per_fase": { … }, "menunggu_saya": 1, "perlu_laporan_saya": 0 }`. Cakupan pribadi, atau semua bila `pantau` |
| `GET /api/beban?q=&urut=aktif_desc&halaman=` | `pantau` | `[ { user_id, nama, nik, aktif, batas, kegiatan: [{ id, nama, status }] } ]` |

## 8. Pengaturan (izin `kegiatan:kelola`)

| Metode & jalur | Keterangan |
|---|---|
| `GET/POST /api/pengaturan/posisi`, `PUT/DELETE /api/pengaturan/posisi/{id}` | Posisi panitia `{ nama, urutan, aktif }`. Posisi "Ketua" bersifat sistem (tidak bisa dihapus/diubah namanya). Posisi yang sudah dipakai hanya bisa dinonaktifkan |
| `GET /api/pengaturan/jenjang` / `PUT /api/pengaturan/jenjang` | `[ { "kode_jabatan": "wadek1", "tingkat": 2 } ]` — diganti utuh. Kode jabatan harus ada di `inti.jabatan_pengguna` |
| `GET /api/pengaturan/batas-beban` / `PUT /api/pengaturan/batas-beban` | `{ "bawaan": 7, "pengecualian": [ { "user_id": "uuid", "batas": 10 } ] }` |

## 9. Audit (`inti.audit_log`, best-effort setelah commit)

| `action` | Kapan |
|---|---|
| `kegiatan_tor.buat` / `.ubah` / `.hapus` / `.ajukan` / `.batalkan` | aksi TOR |
| `kegiatan_tor.setujui` / `.revisi` / `.tolak` | keputusan TOR (metadata: tingkat) |
| `kegiatan_laporan.ubah` / `.ajukan` / `.setujui` / `.revisi` | laporan |
| `kegiatan_berkas.unggah` / `.hapus` / `.unduh` | berkas (metadata: jenis, tanpa nama berkas) |
| `kegiatan_dokumen.unduh` | PDF TOR/laporan diunduh (metadata: jenis) |
| `kegiatan_pengaturan.ubah` | posisi, jenjang, batas beban |

`resource` = `kegiatan` / `kegiatan_berkas` / `kegiatan_pengaturan`, `resource_id` = UUID objek, dan metadata `dsm` diisi bila sesi menyamar.

## 10. Skema DB ringkas (skema `kegiatan`)

```
posisi(id, nama UNIQUE, urutan, aktif, sistem bool)
jenjang_penyetuju(kode_jabatan PK, tingkat smallint CHECK 1..3)
batas_beban(user_id PK → inti.users, batas smallint)          -- pengecualian; bawaan di pengaturan
pengaturan(kunci PK, nilai jsonb)                              -- mis. batas_beban_bawaan = 7
kegiatan(id, versi, status, nama, tempat, mulai, jam_mulai, selesai, jam_selesai,
         pendahuluan, tujuan, bentuk_kegiatan, penutup,
         capaian, evaluasi, penutup_laporan,
         pengaju_id, menunggu_tahap, menunggu_tingkat,
         revisi_kembali_ke_tingkat,                             -- null bila tidak sedang revisi
         dibuat, diperbarui)
penyetuju_kegiatan(kegiatan_id, tingkat, user_id, PK(kegiatan_id, tingkat))
panitia(id, kegiatan_id, posisi_id, user_id, urutan)
rundown(id, kegiatan_id, tanggal, jam, kegiatan, keterangan, urutan)
anggaran(id, kegiatan_id, komponen, volume, harga_satuan bigint, jumlah bigint, urutan)
persetujuan(id, kegiatan_id, tahap, tingkat, keputusan, catatan, kembali_ke, oleh_id, waktu)   -- append-only (REVOKE UPDATE/DELETE)
berkas(id, kegiatan_id, jenis, nama_asli, nama_simpan, mime, ukuran, sha256, pengunggah_id, diunggah)
```
`user_id` merujuk `inti.users(id)`; nama dan NIK selalu di-join dari `inti.pengguna_publik`.
