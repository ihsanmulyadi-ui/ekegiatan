# PRD — eKegiatan (modul fk-apps)

> Status: **DRAF v2** — keputusan pemilik proses (30 Nov 2026) sudah dimasukkan;
> menunggu tinjauan PSITEK.
> Disusun dari aplikasi lama "Manajemen Kegiatan FK Unisba" (Laravel/Filament)
> dan disesuaikan dengan spesifikasi modul fk-apps. Bagian bertanda **[ASUMSI]**
> belum dikonfirmasi; daftar lengkapnya ada di §10.

## 1. Identitas modul

| | |
|---|---|
| Nama aplikasi | **eKegiatan** — Pengajuan & Pelaporan Kegiatan FK Unisba |
| Kode modul | `kegiatan` (dipakai di URL `/kegiatan`, skema DB `kegiatan`, prefiks izin `kegiatan:`) |
| Ikon (lucide) | `CalendarCheck` |
| Pengguna | Pegawai FK (dosen & tendik). Bukan untuk mahasiswa maupun pihak luar |

## 2. Masalah

Setiap kegiatan fakultas (pelatihan, seminar, bakti sosial, workshop) wajib punya
**TOR/KAK** yang disetujui berjenjang, **SK panitia**, dan **laporan** sesudah kegiatan
yang juga disetujui. Selama ini prosesnya berjalan lewat berkas Word dan tanda tangan
manual. Akibatnya:

- Status pengajuan sulit dilacak (berkas ada di meja siapa?).
- Format TOR dan laporan tidak seragam. Nominal anggaran dan terbilang sering salah ketik.
- Laporan sering terlambat atau terlupa setelah kegiatan selesai.
- Beban kepanitiaan tidak merata. Ada pegawai yang menjadi panitia di banyak
  kegiatan sekaligus, dan tidak ada yang memantau.

## 3. Tujuan & ukuran keberhasilan

1. Semua TOR dan laporan kegiatan FK diajukan dan disetujui di satu tempat, dengan riwayat lengkap.
2. Dokumen TOR dan laporan dibuat otomatis sebagai PDF dalam format baku berkop FK Unisba.
3. Penyetuju mendapat notifikasi lonceng saat ada yang menunggu persetujuannya.
4. Tidak ada pegawai yang melebihi batas kegiatan aktif (bawaan 7).
5. Pimpinan dapat melihat rekap kegiatan per status dan beban panitia.

## 4. Peran & izin

Akun, login, dan jabatan seluruhnya berasal dari **inti fk-apps**. Modul ini
**tidak** punya tabel pengguna maupun halaman login.

### 4.1 Izin modul (`sumber` = `kegiatan`)

| Izin | Fungsi | Sensitif |
|---|---|---|
| `kegiatan:buka` | Membuka modul; melihat kegiatan yang melibatkan dirinya | tidak |
| `kegiatan:ajukan` | Membuat draf TOR, mengajukan, mengisi laporan, mengunggah SK & lampiran | tidak |
| `kegiatan:setujui` | Dapat **dipilih** sebagai penyetuju. Aksi setujui/revisi/tolak hanya berlaku pada kegiatan yang menunjuk dirinya | tidak |
| `kegiatan:pantau` | Melihat **semua** kegiatan, rekap, dan beban kepanitiaan seluruh pegawai | ya (memuat RAB) |
| `kegiatan:kelola` | Mengelola data master: posisi panitia, pemetaan jabatan → tingkat penyetuju, batas beban | tidak |

### 4.2 Pemetaan peran inti → izin (disetujui)

| Peran inti | Izin |
|---|---|
| `pelaksana` (pegawai biasa) | buka, ajukan |
| `pimpinan` | buka, ajukan, setujui, pantau |
| `admin`, `super_admin` | semua izin |
| `pengelola_kegiatan` (peran baru milik modul, mis. staf dekanat/TU) | buka, pantau, kelola |

### 4.3 Aturan tingkat objek (dicek dari DB setiap permintaan)

- **Pengaju** (pembuat) dan **Ketua panitia** boleh mengubah kegiatan hanya saat status `draf`, `revisi_tor`, atau `revisi_laporan`.
- **Penyetuju** hanya bisa memutuskan kegiatan yang menunjuk dirinya pada tingkat yang sedang menunggu. Ini memperbaiki celah aplikasi lama, di mana semua Wadek/Kaunit bisa menyetujui.
- Pengguna tanpa `kegiatan:pantau` hanya melihat kegiatan tempat ia menjadi pengaju, panitia, atau penyetuju.
- Berkas hanya bisa diunduh oleh pihak yang berhak melihat kegiatan tersebut.

## 5. Alur utama

### 5.1 Status kegiatan

```
draf ──ajukan──▶ menunggu_tor ──(setujui di setiap tingkat)──▶ disetujui
  ▲                 │  revisi                                   │ (setelah tanggal selesai)
  └── revisi_tor ◀──┘                                           ▼
                    │  tolak ──▶ ditolak            laporan diajukan
                                                           ▼
                    revisi_laporan ◀──revisi── menunggu_laporan ──setujui semua──▶ selesai
draf/menunggu_tor/revisi_tor/disetujui (sebelum mulai) ──batalkan──▶ dibatalkan
```

Saat status `disetujui`, frontend menampilkan **fase** yang dihitung dari tanggal:
*Akan berlangsung* → *Sedang berlangsung* → *Perlu laporan*.

### 5.2 Persetujuan berjenjang

Urutan tingkat: **Ketua Unit (opsional) → Wakil Dekan → Dekan**.
- Saat membuat TOR, pengaju **memilih** satu Wakil Dekan (wajib) dan satu Ketua Unit (opsional). Dekan terisi otomatis.
- Kandidat penyetuju diambil dari `inti.jabatan_pengguna` dan dipetakan ke tingkat lewat tabel `jenjang_penyetuju`, yang dikelola pemegang `kegiatan:kelola` (A3).
- Laporan disetujui oleh **penyetuju yang sama** dengan TOR, dalam urutan yang sama.
- Setiap keputusan dicatat di riwayat: siapa, kapan, keputusan apa, catatan.
- **Revisi** mengembalikan kegiatan ke pengaju disertai catatan wajib. Saat meminta revisi,
  pejabat **memilih** jalur persetujuan setelah pengaju memperbaiki dan mengajukan ulang:
  - **Hanya saya**: pengajuan ulang langsung kembali ke pejabat yang meminta revisi.
    Persetujuan pejabat di bawahnya tetap berlaku.
  - **Ulang dari pejabat di bawah saya**: pengajuan ulang dimulai lagi dari tingkat pertama
    (Ketua Unit bila ada, atau Wakil Dekan). Semua pejabat di bawahnya memeriksa ulang.

  Pilihan ini hanya muncul bila ada pejabat di bawahnya. Untuk pejabat tingkat pertama,
  pengajuan ulang selalu kembali ke dirinya. Aturan yang sama berlaku untuk revisi laporan.
- **Tolak** bersifat final (catatan wajib).

### 5.3 Alur per peran

1. **Pengaju** membuat draf TOR berisi:
   - nama, tempat, tanggal dan jam mulai/selesai;
   - pendahuluan, tujuan, bentuk kegiatan, penutup (teks kaya terbatas);
   - susunan panitia (posisi + pegawai) dan rundown (tanggal, jam, kegiatan, keterangan);
   - RAB (komponen, volume, harga satuan, jumlah);
   - lampiran dan pilihan penyetuju.

   Setelah itu pengaju klik **Ajukan**. Sistem memvalidasi: tepat satu Ketua, pengaju ada di daftar panitia, dan **beban panitia tidak melebihi batas**.
2. **Penyetuju** menerima notifikasi, membuka TOR (pratinjau PDF), lalu memilih **Setujui / Minta revisi / Tolak**. Bila minta revisi, ia juga memilih jalurnya (§5.2).
3. Setelah disetujui Dekan, panitia mendapat notifikasi. Pengaju atau Ketua dapat **mengunggah SK panitia** (PDF).
4. Setelah tanggal selesai, pengaju atau Ketua mengisi **laporan**: capaian, evaluasi & tindak lanjut, penutup, lampiran. Lalu laporan diajukan.
5. Laporan disetujui berjenjang seperti TOR. Setelah disetujui Dekan, status kegiatan menjadi **selesai**.
6. **Unduh TOR / Laporan (PDF)**: berkas PDF dibuat **di server** dalam format baku berkop
   FK Unisba. Isinya lembar pengesahan dengan status persetujuan setiap pejabat, tabel rundown,
   tabel RAB dengan total dan terbilang, serta tahun ajaran. PDF bisa dilihat langsung di
   browser atau diunduh. Pembuatan PDF memakai pustaka Rust murni di dalam biner backend
   (rencana: **Typst** sebagai pustaka, dengan font tertanam), tanpa Chromium dan tanpa
   layanan tambahan, sesuai larangan di spesifikasi fk-apps.

### 5.4 Beban kepanitiaan

- **Kegiatan aktif** = kegiatan berstatus `menunggu_tor`, `revisi_tor`, `disetujui`, `menunggu_laporan`, atau `revisi_laporan` di mana pegawai tersebut menjadi panitia. Draf, ditolak, dibatalkan, dan selesai tidak dihitung **[ASUMSI]**.
- Batas bawaan **7** per pegawai, dan bisa diubah per pegawai oleh pemegang `kegiatan:kelola`.
- Pengecekan dilakukan saat **Ajukan** (bukan saat menyimpan draf). Bila ada panitia yang penuh, pengajuan ditolak dengan daftar nama yang melebihi batas.
- Halaman **Beban Panitia** (`kegiatan:pantau`) menampilkan jumlah kegiatan aktif per pegawai beserta batasnya.

### 5.5 Notifikasi lonceng

| Peristiwa | Penerima |
|---|---|
| TOR/laporan diajukan atau naik ke tingkat berikutnya | Penyetuju tingkat yang menunggu |
| Disetujui penuh / diminta revisi / ditolak | Pengaju & Ketua |
| TOR disetujui Dekan | Seluruh panitia |
| Kegiatan dibatalkan | Penyetuju yang sudah terlibat & panitia |

Pengingat laporan terlambat (penjadwal) **tidak** masuk versi 1 (lihat §9).

## 6. Halaman (frontend, `basePath=/kegiatan`)

| Halaman | Isi | Izin |
|---|---|---|
| `/dashboard` | Ringkasan jumlah per status/fase, daftar "Menunggu persetujuan saya", "Perlu laporan" | buka |
| `/dashboard/kegiatan` | Daftar kegiatan + filter status, pencarian, cakupan (saya / perlu persetujuan / semua) | buka |
| `/dashboard/kegiatan/baru`, `/[id]/ubah` | Formulir TOR | ajukan |
| `/dashboard/kegiatan/[id]` | Detail, riwayat persetujuan, berkas, pratinjau & unduh PDF TOR/laporan, tombol aksi sesuai status & hak | buka (+ aturan objek) |
| `/dashboard/kegiatan/[id]/laporan` | Formulir laporan | ajukan (+ pengaju/ketua) |
| `/dashboard/beban` | Beban kepanitiaan seluruh pegawai | pantau |
| `/dashboard/pengaturan/posisi`, `/jenjang`, `/batas-beban` | Data master | kelola |

## 7. Data yang dikelola

| Data | Keterangan | Sifat |
|---|---|---|
| Kegiatan | nama, tempat, waktu, isi TOR, isi laporan, status | internal |
| Panitia | relasi kegiatan ↔ `inti.users` + posisi | **pribadi** (keterlibatan pegawai) |
| Rundown | tanggal, jam, kegiatan, keterangan | internal |
| RAB | komponen, volume, harga satuan, jumlah (rupiah, bilangan bulat) | **sensitif** (keuangan) |
| Persetujuan | riwayat keputusan + catatan (append-only) | internal |
| Berkas | lampiran TOR, lampiran laporan, SK panitia (PDF/JPG/PNG, maks 10 MB) **[ASUMSI]** | **sensitif** (SK memuat nama & NIK) |
| Master | posisi panitia, jenjang penyetuju, batas beban | internal |

Nama, NIK, dan jabatan pegawai **tidak disalin**. Data tersebut selalu dibaca dari
view inti (`pengguna_publik`, `jabatan_pengguna`). Log audit tidak memuat isi TOR,
nominal, maupun data pribadi.

## 8. Peta dari aplikasi lama → modul baru

| Aplikasi lama (Laravel) | Modul baru |
|---|---|
| Tabel `users` + login Nomor ID + password | Dihapus. Pakai akun & SSO fk-apps (`inti.users`) |
| `roles` (Dekan/Wadek/Kaunit, level 1–4) | `inti.jabatan_pengguna` + tabel `jenjang_penyetuju` (kode jabatan → tingkat) |
| `users.max_event` | Tabel `batas_beban` (bawaan 7 + pengecualian per pegawai) |
| Kolom `approved1/2/3`, `approved_report1/2/3` | Tabel `persetujuan` (riwayat, tahap TOR/laporan, tingkat, keputusan, catatan) |
| PDF lewat Browsershot/Chromium | PDF dibuat di backend Rust (Typst tertanam), tanpa Chromium |
| Unggah ke S3 | Disk lokal `KEGIATAN_BERKAS_ROOT` di luar web root, nama acak, cek magic bytes |
| Route PDF publik tanpa login | Semua rute butuh token + aturan objek |
| Semua Wadek/Kaunit bisa menyetujui | Hanya penyetuju yang ditunjuk |
| Bisa diubah setelah disetujui | Terkunci; hanya bisa dibatalkan |
| Teks kaya dirender mentah (`{!! !!}`) | Teks kaya disanitasi di backend (daftar putih tag) sebelum disimpan |
| Tidak ada tolak/revisi | Ada revisi (dengan catatan, pejabat memilih jalur ulang) & tolak |
| Satu orang satu posisi per kegiatan | Satu orang boleh memegang lebih dari satu posisi; beban tetap dihitung 1 kegiatan **[ASUMSI]** |
| Tahun ajaran dari tanggal hari ini | Tahun ajaran dari **tanggal mulai kegiatan** (mulai September) **[ASUMSI]** |
| Error 500 bila tanpa Ketua / tanpa Dekan | Divalidasi saat ajukan; pesan galat jelas |

## 9. Di luar cakupan versi 1

Pencairan dana & realisasi anggaran, tanda tangan elektronik tersertifikasi,
pengingat terjadwal, ekspor Excel, integrasi kalender, dan akses mahasiswa/pihak luar.

## 10. Keputusan & asumsi

### 10.1 Sudah diputuskan (30 Nov 2026)

| # | Hal | Keputusan |
|---|---|---|
| A1 | Kode modul | `kegiatan` |
| A2 | Pemetaan peran → izin | Sesuai §4.2, termasuk peran baru `pengelola_kegiatan` |
| A3 | Penentuan pejabat penyetuju | Kode jabatan inti dipetakan ke tingkat lewat halaman *Pengaturan → Jenjang penyetuju* oleh pemegang `kegiatan:kelola`. PSITEK diminta memberikan daftar kode jabatan yang ada untuk pengisian awal |
| A4 | Format dokumen | **PDF dibuat di server** (Rust murni, tanpa Chromium) |
| A5 | Jalur setelah revisi | **Dipilih pejabat** saat meminta revisi: *hanya saya* atau *ulang dari pejabat di bawah saya* (§5.2) |

### 10.2 Masih asumsi (dipakai sebagai bawaan bila tidak ada koreksi)

| # | Pertanyaan | Bawaan |
|---|---|---|
| A6 | Definisi "kegiatan aktif" untuk beban & batas bawaan | Seperti §5.4, batas 7 |
| A7 | Jenis & ukuran berkas | PDF/JPG/PNG, maks 10 MB per berkas, maks 10 lampiran per tahap |
| A8 | Awal tahun ajaran | September |
| A9 | Satu orang lebih dari satu posisi dalam satu kegiatan | Boleh |
| A10 | Migrasi data aplikasi lama | Tidak perlu |
| A11 | Kop & lembar pengesahan | Logo FK Unisba dan format TOR lama |
| A12 | Pustaka PDF | Typst (pustaka Rust); bila PSITEK keberatan dengan ukurannya, alternatifnya `printpdf` |
