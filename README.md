# eKegiatan — modul fk-apps FK Unisba

Pengajuan TOR kegiatan, persetujuan berjenjang (Ketua Unit → Wakil Dekan → Dekan),
SK panitia, laporan kegiatan, PDF berkop otomatis, dan pemantauan beban kepanitiaan.

- Kode modul: **`kegiatan`** · URL: `https://fk-apps.unisba.ac.id/kegiatan`
- Login, akun, jabatan, dan izin: dari **inti fk-apps** (tidak ada tabel pengguna di modul ini)
- Dokumen rancangan: [`docs/PRD.md`](docs/PRD.md), [`docs/KONTRAK-API.md`](docs/KONTRAK-API.md)
- Manifes: [`fkapps-modul.json`](fkapps-modul.json)

| Lapisan | Teknologi |
|---|---|
| Backend | Rust 2021, axum 0.8, tokio, sqlx 0.9 (kueri runtime), jsonwebtoken 11 (rust_crypto, EdDSA), reqwest 0.12 (rustls), tower-http 0.7, **Typst 0.15** (PDF di dalam proses) |
| Frontend | Next.js 16.4.3 (App Router), React 19.2, TypeScript 6, Tailwind CSS 4, lucide-react, clsx, bun |
| Basis data | PostgreSQL 18 (diuji juga di 16), skema `kegiatan`, migrasi sqlx |

---

## Demo cepat di laptop (Docker Desktop)

Folder [`demo/`](demo/PANDUAN-DEMO.md): klik dua kali `demo/JALANKAN-DEMO.command` (Mac) atau
`cd demo && docker compose up -d --build`, lalu buka <http://localhost:3000/kegiatan/dashboard>.
Berisi PostgreSQL, backend, frontend, server login tiruan, dan **data contoh fiktif** (7 kegiatan
di berbagai tahap). Docker **hanya** untuk demo; produksi tetap biner musl + PM2 sesuai spesifikasi.

## Menjalankan di lokal (tanpa fk-apps)

Kebutuhan: PostgreSQL, Rust stable, bun.

```bash
# 1) Basis data: skema inti tiruan + migrasi modul + data pasca-migrasi (semua data FIKTIF)
PGURL_SUPER=postgres://postgres@127.0.0.1:5432 dev/siapkan-db.sh

# 2) Server login tiruan (JWKS Ed25519, /masuk, segarkan, keluar) — port 8090
cd dev/inti-tiruan && bun run server.ts

# 3) Backend — port 8085
cd backend
cat > .env <<'ENV'
BIND_ADDR=127.0.0.1:8085
DATABASE_URL=postgres://kegiatan_app:dev_app_sandi@127.0.0.1:5432/kegiatan_dev
KEGIATAN_MIGRASI_DATABASE_URL=postgres://kegiatan_owner:dev_owner_sandi@127.0.0.1:5432/kegiatan_dev
INTI_URL=http://127.0.0.1:8090
INTI_ISSUER=https://fk-apps.unisba.ac.id
KEGIATAN_BERKAS_ROOT=/tmp/kegiatan-berkas
ENV
cargo run

# 4) Frontend — port 3000 (rute /masuk & /api/inti/* diteruskan ke server tiruan)
cd frontend && bun install
INTI_TIRUAN_ORIGIN=http://127.0.0.1:8090 bun run dev
```

Buka <http://localhost:3000/kegiatan/dashboard>. Anda akan diarahkan ke `/masuk` (tiruan)
untuk memilih akun contoh:

| Akun | Peran / jabatan contoh |
|---|---|
| `dosen1`, `dosen2`, `dosen3`, `tendik1`, `tendik2` | pelaksana (mengajukan) |
| `kaunit` (Ketua Unit MEU), `kaprodi` | pimpinan, tingkat 3 |
| `wadek1`, `wadek2`, `wadek3` | pimpinan, tingkat 2 |
| `dekan` | pimpinan, tingkat 1 |
| `tu` | pelaksana + `pengelola_kegiatan` (pantau & kelola) |
| `admin` | super_admin |

Server tiruan **tidak** ikut ke produksi. Kode backend/frontend tidak punya jalan pintas login.

## Pemeriksaan (sama dengan CI)

```bash
# backend (uji integrasi butuh DB berisi dev/inti-tiruan.sql; tanpa variabel ini uji integrasi dilewati)
cd backend
export TEST_DATABASE_URL=postgres://kegiatan_app:dev_app_sandi@127.0.0.1:5432/kegiatan_uji
export TEST_MIGRASI_DATABASE_URL=postgres://kegiatan_owner:dev_owner_sandi@127.0.0.1:5432/kegiatan_uji
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test

# frontend
cd frontend
bun run typecheck && bun run lint && bun test src && bun run build
```

## Produksi

- **Backend**: biner statis musl, dijalankan PM2 di belakang nginx.
  ```bash
  sudo apt install musl-tools            # untuk `ring` (satu-satunya bagian ber-C, via build script)
  rustup target add x86_64-unknown-linux-musl
  cd backend && cargo build --release --target x86_64-unknown-linux-musl
  ```
  Pohon dependensi tidak memuat OpenSSL maupun aws-lc. Templat PDF, font (Libertinus,
  dari `typst-assets`), dan logo FK Unisba tertanam di biner. Tidak perlu Chromium.
  Migrasi berjalan otomatis saat start memakai `KEGIATAN_MIGRASI_DATABASE_URL` (peran pemilik).
  Atur `KEGIATAN_HANYA_MIGRASI=true` untuk menjalankan migrasi saja lalu keluar.
- **Frontend**: `bun run build` lalu `next start` (port bawaan 3010) di bawah PM2.
  Env build: `NEXT_PUBLIC_BASE_PATH=/kegiatan`, `NEXT_PUBLIC_API_URL=/kegiatan`,
  `BACKEND_ORIGIN=http://127.0.0.1:8085`, `NEXT_PUBLIC_PORTAL_URL=` (kosong).
  **Jangan** mengisi `INTI_TIRUAN_ORIGIN` di produksi.
- **nginx**: `/kegiatan/api/` → backend (atau biarkan Next me-rewrite), `/kegiatan/` → Next.

### Variabel lingkungan backend

| Variabel | Wajib | Keterangan |
|---|---|---|
| `BIND_ADDR` | – | bawaan `127.0.0.1:8085` |
| `DATABASE_URL` | ya | peran `kegiatan_app` (DML saja) |
| `KEGIATAN_MIGRASI_DATABASE_URL` | ya | peran `kegiatan_owner` (migrasi) |
| `INTI_URL` | ya | origin inti, JWKS di `{INTI_URL}/api/inti/.well-known/jwks.json` |
| `INTI_ISSUER` | ya | nilai `iss` yang diterima |
| `CORS_ORIGINS` | – | dipisah koma; kosong = tanpa CORS (same-origin) |
| `MODUL_BASE_PATH` | – | bawaan `/kegiatan` |
| `PUBLIC_URL` | – | URL publik modul |
| `KEGIATAN_BERKAS_ROOT` | ya | folder unggahan **di luar web root** |
| `KEGIATAN_BERKAS_MAKS_MB` | – | bawaan 10 |
| `KEGIATAN_PENJADWAL` | – | belum dipakai di versi 1 (`false`) |
| `LOG_LEVEL` | – | mis. `info,sqlx=warn` |

### Kebutuhan dari PSITEK saat `/tambah-modul`

1. Buat peran DB `kegiatan_owner` & `kegiatan_app`, skema `kegiatan` milik `kegiatan_owner`,
   `search_path = kegiatan, inti` untuk keduanya, dan `USAGE` pada skema `inti` untuk keduanya.
2. Beri `kegiatan_owner` hak menulis tabel pendaftaran inti (`modul`, `dictionary`, `permissions`,
   `roles`, `role_permissions`, `menus`, `menu_permissions`) serta `SELECT ... WITH GRANT OPTION` pada
   view `pengguna_publik`, `izin_pengguna`, `peran_pengguna`, `jabatan_pengguna`, `menus`,
   `menu_permissions`, `permissions`, `dictionary`; `SELECT/INSERT/UPDATE/DELETE ... WITH GRANT OPTION`
   pada `notifications`; `INSERT ... WITH GRANT OPTION` pada `audit_log` (+ sequence-nya).
   Contoh lengkap ada di `dev/inti-tiruan.sql` bagian *Hak akses*.
3. Setelah migrasi: isi **Pengaturan → Jenjang penyetuju** (kode jabatan → tingkat 1/2/3) dan
   beri peran `pengelola_kegiatan` ke staf yang mengelola modul.

## Izin & peran

| Izin | Fungsi |
|---|---|
| `kegiatan:buka` | membuka modul; melihat kegiatan yang melibatkan dirinya |
| `kegiatan:ajukan` | membuat/mengajukan TOR, laporan, unggah SK & lampiran |
| `kegiatan:setujui` | dapat ditunjuk sebagai penyetuju (keputusan hanya untuk kegiatan yang menunjuk dirinya) |
| `kegiatan:pantau` | melihat semua kegiatan, RAB, rekap, beban panitia (**sensitif**) |
| `kegiatan:kelola` | posisi panitia, jenjang penyetuju, batas beban |

Pemetaan bawaan: `pelaksana` → buka, ajukan · `pimpinan` → + setujui, pantau ·
`admin`/`super_admin` → semua · `pengelola_kegiatan` (baru) → buka, pantau, kelola.

## Keputusan yang sudah diambil

- PDF TOR & laporan dibuat **di server** (Typst tertanam), lengkap dengan lembar pengesahan dan stempel
  "Disetujui elektronik" per pejabat.
- Revisi: pejabat memilih **"hanya saya"** (pengajuan ulang langsung kembali ke dirinya; persetujuan di
  bawahnya tetap berlaku) atau **"ulang dari pejabat di bawah saya"**. Berlaku untuk TOR dan laporan.
  Bila pengaju mengganti pejabat penyetuju saat revisi, jalur dimulai lagi dari awal.
- Batas beban bawaan 7 kegiatan aktif; diperiksa saat **ajukan**.
- Tahun ajaran dihitung dari tanggal mulai kegiatan (bulan awal September, dapat diubah di tabel
  `kegiatan.pengaturan`, kunci `bulan_awal_tahun_ajaran`).

## Catatan keamanan dependensi

`bun audit` melaporkan 7 advisori tingkat *moderate* pada **next 16.4.3** (diperbaiki di ≥16.4.5).
Versi 16.4.3 dipertahankan karena diwajibkan spesifikasi fk-apps. Sebagian besar advisori menyangkut
fitur yang tidak dipakai modul ini (`use cache`, Edge runtime, optimisasi gambar — `images.unoptimized`),
namun disarankan PSITEK menaikkan versi wajib ke 16.4.6 di spesifikasi.
