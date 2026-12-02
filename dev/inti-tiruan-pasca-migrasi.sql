-- Data pengembangan yang baru bisa dibuat SETELAH migrasi modul berjalan sekali
-- (peran `pengelola_kegiatan` & tabel `kegiatan.jenjang_penyetuju` dibuat oleh migrasi).
-- Jalankan sebagai superuser:  psql -d kegiatan_dev -f dev/inti-tiruan-pasca-migrasi.sql

INSERT INTO inti.user_roles (user_id, role_id)
SELECT u.id, r.id FROM inti.users u, inti.roles r
WHERE u.username = 'tu' AND r.name = 'pengelola_kegiatan'
ON CONFLICT DO NOTHING;

-- Pemetaan jabatan → tingkat penyetuju (di produksi diisi lewat halaman Pengaturan)
INSERT INTO kegiatan.jenjang_penyetuju (kode_jabatan, tingkat) VALUES
  ('dekan', 1),
  ('wadek1', 2), ('wadek2', 2), ('wadek3', 2),
  ('kaprodi_pd', 3), ('kaunit_meu', 3), ('kaunit_publikasi', 3)
ON CONFLICT (kode_jabatan) DO UPDATE SET tingkat = EXCLUDED.tingkat;
