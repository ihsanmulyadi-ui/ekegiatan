# Panduan Demo eKegiatan (di laptop)

Demo ini menjalankan **aplikasi asli** eKegiatan di laptop Anda: backend Rust, frontend
Next.js, PostgreSQL, dan server login **tiruan** pengganti SSO fk-apps.
**Semua nama dan data di demo ini fiktif.**

---

## 1. Persiapan (sekali saja)

1. Pasang **Docker Desktop**: <https://www.docker.com/products/docker-desktop/>
   (pilih *Mac with Apple Silicon* untuk Mac M1/M2/M3/M4, atau *Intel chip* untuk Mac lama).
2. Buka Docker Desktop sekali sampai muncul tulisan *Engine running*. Kalau diminta login,
   boleh dilewati (*Skip*).
3. Ekstrak file ZIP eKegiatan, misalnya ke folder **Dokumen**.

## 2. Menjalankan demo

1. Buka folder `ekegiatan` → `demo`.
2. Klik dua kali **`JALANKAN-DEMO.command`**.
   - Kalau muncul peringatan *"cannot be opened because it is from an unidentified developer"*:
     klik kanan file → **Open** → **Open**.
3. Jendela Terminal akan menampilkan prosesnya.
   - **Pertama kali: 10–20 menit**, karena aplikasi diunduh dan dibangun.
   - Berikutnya kurang dari 1 menit.
4. Setelah muncul **SIAP!**, browser terbuka otomatis di
   **<http://localhost:3000/kegiatan/dashboard>**.

Untuk mematikan: klik dua kali **`HENTIKAN-DEMO.command`** (data tetap tersimpan).
Untuk mengembalikan data ke kondisi awal: **`RESET-DATA-DEMO.command`**.

## 3. Akun contoh

Di halaman **Masuk (tiruan)**, cukup klik salah satu akun (tanpa kata sandi):

| Klik akun | Peran dalam demo |
|---|---|
| **dosen1** — Rina Marlina | Pengaju. Punya TOR yang **perlu revisi** dan satu **draf** |
| **dosen2** — Fajar Nugraha | Ketua kegiatan yang **akan berlangsung** (bisa unggah SK) |
| **tendik1** — Yusuf Ramadhan | Ketua kegiatan yang sudah lewat → **perlu mengisi laporan** |
| **kaunit** — Dewi Lestari | Ketua Unit MEU → ada **TOR menunggu persetujuannya** |
| **wadek1** / **wadek2** / **wadek3** | Wakil Dekan. wadek2 punya **laporan menunggu persetujuan** |
| **dekan** — Prof. Hendra Wiratama | Persetujuan akhir; melihat rekap semua kegiatan |
| **tu** — Dedi Kurniawan | Pengelola: **Beban Panitia** & menu **Pengaturan** |
| **admin** | Akses penuh |

Ganti akun: klik ikon **keluar** (pojok kanan atas), lalu pilih akun lain.

## 4. Skenario demo yang disarankan (± 10 menit)

1. **kaunit** → Dasbor menampilkan *1 menunggu persetujuan saya* dan lonceng berangka 1.
   Buka *Pelatihan Penguji OSCE* → **Lihat TOR** (PDF berkop) → **Beri keputusan → Setujui**.
2. **wadek1** → buka kegiatan yang sama → **Beri keputusan → Minta revisi**.
   Tunjukkan pilihan **"Hanya saya"** dan **"Ulang dari pejabat di bawah saya"**. Isi catatan, kirim.
3. **dosen1** → lonceng berisi permintaan revisi → **Ubah** → perbaiki → **Ajukan ulang**.
   Dengan pilihan "hanya saya", TOR langsung kembali ke Wakil Dekan (Ketua Unit tidak perlu
   menyetujui ulang).
4. **wadek1** lalu **dekan** → setujui. Status menjadi *Akan berlangsung*, dan PDF TOR kini
   memuat **stempel "Disetujui elektronik"** dari tiap pejabat.
5. **tendik1** → *Pelatihan Bantuan Hidup Dasar* → **Isi laporan** → **Simpan & ajukan**.
6. **wadek2** lalu **dekan** → setujui laporan *Bakti Sosial* → status **Selesai**, buka PDF laporan.
7. **tu** → **Beban Panitia** (siapa menjadi panitia di berapa kegiatan aktif) dan
   **Pengaturan → Jenjang penyetuju / Batas beban**.

Tunjukkan juga tampilan di HP: buka alamat yang sama dari browser HP **di laptop yang sama**
(atau perkecil jendela browser), karena tampilannya responsif.

## 5. Kalau ada masalah

| Gejala | Solusi |
|---|---|
| Jendela Terminal: *Docker Desktop belum terpasang* | Pasang Docker Desktop (langkah 1) |
| Lama sekali di "Menyiapkan…" | Wajar pada penyalaan pertama (10–20 menit). Pastikan internet stabil |
| *port is already allocated* / port 3000 dipakai | Tutup aplikasi lain yang memakai port 3000, lalu jalankan lagi |
| Halaman kosong / galat setelah SIAP | Tunggu 30 detik lalu muat ulang (Cmd+R) |
| Ingin mulai dari data awal | `RESET-DATA-DEMO.command`, lalu `JALANKAN-DEMO.command` |

Hal yang **berbeda dari produksi**: halaman *Masuk* di demo adalah tiruan (di fk-apps login
memakai akun Portal), dan akun/jabatan berasal dari data contoh, bukan database pegawai fakultas.
