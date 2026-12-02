INSERT INTO kegiatan.posisi (nama, urutan, sistem) VALUES
  ('Ketua', 1, true),
  ('Wakil Ketua', 2, false),
  ('Sekretaris', 3, false),
  ('Bendahara', 4, false),
  ('Acara', 5, false),
  ('Konsumsi', 6, false),
  ('Perlengkapan & Logistik', 7, false),
  ('Humas & Dokumentasi', 8, false),
  ('IT', 9, false),
  ('Anggota', 10, false)
ON CONFLICT (nama) DO NOTHING;

INSERT INTO kegiatan.pengaturan (kunci, nilai) VALUES
  ('batas_beban_bawaan', '7'::jsonb),
  ('bulan_awal_tahun_ajaran', '9'::jsonb)
ON CONFLICT (kunci) DO NOTHING;
