-- Data minimum untuk uji integrasi (dijalankan dengan peran pemilik setelah migrasi).
-- Mengandalkan akun contoh FIKTIF dari dev/inti-tiruan.sql.
INSERT INTO kegiatan.jenjang_penyetuju (kode_jabatan, tingkat) VALUES
  ('dekan', 1), ('wadek1', 2), ('wadek2', 2), ('wadek3', 2),
  ('kaprodi_pd', 3), ('kaunit_meu', 3), ('kaunit_publikasi', 3)
ON CONFLICT (kode_jabatan) DO UPDATE SET tingkat = EXCLUDED.tingkat;
