-- =====================================================================
-- Data contoh untuk DEMO eKegiatan. SEMUA DATA FIKTIF.
-- Dijalankan SETELAH dev/inti-tiruan.sql, migrasi modul, dan
-- dev/inti-tiruan-pasca-migrasi.sql. Tanggal mengikuti hari demo (CURRENT_DATE).
-- Hanya diisi bila tabel kegiatan masih kosong.
-- =====================================================================

DO $$
DECLARE
  -- akun contoh dari dev/inti-tiruan.sql
  u_dekan   uuid := '00000000-0000-4000-8000-000000000002';
  u_wadek1  uuid := '00000000-0000-4000-8000-000000000003';
  u_wadek2  uuid := '00000000-0000-4000-8000-000000000004';
  u_wadek3  uuid := '00000000-0000-4000-8000-000000000005';
  u_kaunit  uuid := '00000000-0000-4000-8000-000000000006';
  u_dosen1  uuid := '00000000-0000-4000-8000-000000000008';
  u_dosen2  uuid := '00000000-0000-4000-8000-000000000009';
  u_dosen3  uuid := '00000000-0000-4000-8000-00000000000a';
  u_tendik1 uuid := '00000000-0000-4000-8000-00000000000b';
  u_tendik2 uuid := '00000000-0000-4000-8000-00000000000c';
  u_tu      uuid := '00000000-0000-4000-8000-00000000000d';
  p_ketua uuid; p_sekretaris uuid; p_bendahara uuid; p_acara uuid; p_konsumsi uuid; p_logistik uuid; p_humas uuid; p_it uuid;
  k uuid;
  hari date := CURRENT_DATE;
  pendahuluan text := '<p>Fakultas Kedokteran Universitas Islam Bandung berkomitmen meningkatkan mutu tridarma perguruan tinggi. Kegiatan ini dirancang untuk mendukung <strong>peningkatan kompetensi</strong> sivitas akademika sesuai rencana strategis fakultas.</p>';
  tujuan text := '<ol><li>Meningkatkan pengetahuan dan keterampilan peserta.</li><li>Memperkuat kolaborasi antarunit di lingkungan fakultas.</li><li>Menghasilkan luaran yang dapat ditindaklanjuti.</li></ol>';
  bentuk text := '<p>Kegiatan dilaksanakan dalam bentuk paparan narasumber, diskusi kelompok, dan praktik langsung.</p>';
  penutup text := '<p>Demikian kerangka acuan ini kami susun. Atas perhatian dan persetujuan Bapak/Ibu, kami ucapkan terima kasih.</p>';
BEGIN
  IF EXISTS (SELECT 1 FROM kegiatan.kegiatan) THEN
    RAISE NOTICE 'Data demo sudah ada, dilewati.';
    RETURN;
  END IF;

  SELECT id INTO p_ketua FROM kegiatan.posisi WHERE nama = 'Ketua';
  SELECT id INTO p_sekretaris FROM kegiatan.posisi WHERE nama = 'Sekretaris';
  SELECT id INTO p_bendahara FROM kegiatan.posisi WHERE nama = 'Bendahara';
  SELECT id INTO p_acara FROM kegiatan.posisi WHERE nama = 'Acara';
  SELECT id INTO p_konsumsi FROM kegiatan.posisi WHERE nama = 'Konsumsi';
  SELECT id INTO p_logistik FROM kegiatan.posisi WHERE nama = 'Perlengkapan & Logistik';
  SELECT id INTO p_humas FROM kegiatan.posisi WHERE nama = 'Humas & Dokumentasi';
  SELECT id INTO p_it FROM kegiatan.posisi WHERE nama = 'IT';

  -- 1) Menunggu persetujuan Ketua Unit ------------------------------------------
  INSERT INTO kegiatan.kegiatan (status, nama, tempat, mulai, jam_mulai, selesai, jam_selesai,
      pendahuluan, tujuan, bentuk_kegiatan, penutup, pengaju_id, menunggu_tahap, menunggu_tingkat, versi, dibuat)
  VALUES ('menunggu_tor', 'Pelatihan Penguji OSCE untuk Dosen Baru', 'Skills Lab Lt. 3 FK Unisba',
      hari + 21, '08:00', hari + 21, '15:00', pendahuluan, tujuan, bentuk, penutup, u_dosen1, 'tor', 3, 3, now() - interval '2 days')
  RETURNING id INTO k;
  INSERT INTO kegiatan.penyetuju_kegiatan VALUES (k, 3, u_kaunit), (k, 2, u_wadek1), (k, 1, u_dekan);
  INSERT INTO kegiatan.panitia (kegiatan_id, posisi_id, user_id, urutan) VALUES
    (k, p_ketua, u_dosen1, 0), (k, p_sekretaris, u_tendik2, 1), (k, p_acara, u_dosen3, 2), (k, p_it, u_tendik1, 3);
  INSERT INTO kegiatan.rundown (kegiatan_id, tanggal, jam, kegiatan, keterangan, urutan) VALUES
    (k, hari + 21, '08:00', 'Registrasi peserta', '', 0),
    (k, hari + 21, '08:30', 'Pembukaan oleh Wakil Dekan I', '', 1),
    (k, hari + 21, '09:00', 'Standar penilaian OSCE', 'Narasumber MEU', 2),
    (k, hari + 21, '13:00', 'Simulasi menguji di stase', 'Skills Lab', 3),
    (k, hari + 21, '14:30', 'Evaluasi dan penutupan', '', 4);
  INSERT INTO kegiatan.anggaran (kegiatan_id, komponen, volume, harga_satuan, jumlah, urutan) VALUES
    (k, 'Konsumsi peserta', '30 orang', 75000, 2250000, 0),
    (k, 'Honor narasumber', '2 orang', 1500000, 3000000, 1),
    (k, 'ATK dan penggandaan', '1 paket', 500000, 500000, 2);
  INSERT INTO kegiatan.persetujuan (kegiatan_id, tahap, tingkat, keputusan, oleh_id, waktu)
    VALUES (k, 'tor', NULL, 'diajukan', u_dosen1, now() - interval '1 day');
  INSERT INTO inti.notifications (user_id, kind, title, body, link, modul, created_at) VALUES
    (u_kaunit, 'persetujuan', 'Menunggu persetujuan TOR: Pelatihan Penguji OSCE untuk Dosen Baru',
     'Rina Marlina, dr., M.Kes. mengajukan TOR kegiatan untuk Anda setujui.', '/dashboard/kegiatan/' || k, 'kegiatan', now() - interval '1 day');

  -- 2) Disetujui, akan berlangsung ------------------------------------------------
  INSERT INTO kegiatan.kegiatan (status, nama, tempat, mulai, jam_mulai, selesai, jam_selesai,
      pendahuluan, tujuan, bentuk_kegiatan, penutup, pengaju_id, versi, dibuat)
  VALUES ('disetujui', 'Workshop Penulisan Artikel Ilmiah Bereputasi', 'Aula FK Unisba',
      hari + 7, '08:30', hari + 8, '16:00', pendahuluan, tujuan, bentuk, penutup, u_dosen2, 6, now() - interval '10 days')
  RETURNING id INTO k;
  INSERT INTO kegiatan.penyetuju_kegiatan VALUES (k, 2, u_wadek1), (k, 1, u_dekan);
  INSERT INTO kegiatan.panitia (kegiatan_id, posisi_id, user_id, urutan) VALUES
    (k, p_ketua, u_dosen2, 0), (k, p_bendahara, u_tu, 1), (k, p_sekretaris, u_tendik2, 2),
    (k, p_acara, u_dosen1, 3), (k, p_logistik, u_tendik1, 4);
  INSERT INTO kegiatan.rundown (kegiatan_id, tanggal, jam, kegiatan, keterangan, urutan) VALUES
    (k, hari + 7, '08:30', 'Pembukaan', '', 0),
    (k, hari + 7, '09:00', 'Strategi memilih jurnal bereputasi', 'Narasumber eksternal', 1),
    (k, hari + 8, '09:00', 'Praktik menulis abstrak', 'Kelompok kecil', 2),
    (k, hari + 8, '15:00', 'Penutupan', '', 3);
  INSERT INTO kegiatan.anggaran (kegiatan_id, komponen, volume, harga_satuan, jumlah, urutan) VALUES
    (k, 'Konsumsi 2 hari', '50 orang x 2 hari', 80000, 8000000, 0),
    (k, 'Honor narasumber eksternal', '2 orang', 2500000, 5000000, 1),
    (k, 'Sertifikat', '50 lembar', 15000, 750000, 2);
  INSERT INTO kegiatan.persetujuan (kegiatan_id, tahap, tingkat, keputusan, oleh_id, waktu) VALUES
    (k, 'tor', NULL, 'diajukan', u_dosen2, now() - interval '9 days'),
    (k, 'tor', 2, 'setujui', u_wadek1, now() - interval '8 days'),
    (k, 'tor', 1, 'setujui', u_dekan, now() - interval '7 days');

  -- 3) Laporan menunggu persetujuan Wakil Dekan II -------------------------------
  INSERT INTO kegiatan.kegiatan (status, nama, tempat, mulai, jam_mulai, selesai, jam_selesai,
      pendahuluan, tujuan, bentuk_kegiatan, penutup, capaian, evaluasi, penutup_laporan,
      pengaju_id, menunggu_tahap, menunggu_tingkat, versi, dibuat)
  VALUES ('menunggu_laporan', 'Bakti Sosial Kesehatan Desa Binaan', 'Desa Cibiru Wetan, Kab. Bandung',
      hari - 14, '07:00', hari - 14, '13:00', pendahuluan, tujuan, bentuk, penutup,
      '<p>Pemeriksaan kesehatan gratis diberikan kepada <strong>230 warga</strong>. Sebanyak 18 warga dirujuk ke puskesmas untuk pemeriksaan lanjutan.</p>',
      '<ul><li>Antrean pendaftaran sempat menumpuk.</li><li>Tindak lanjut: pendaftaran dibuka sejak H-1 melalui kader desa.</li></ul>',
      '<p>Demikian laporan ini kami sampaikan. Terima kasih atas dukungan pimpinan fakultas.</p>',
      u_dosen3, 'laporan', 2, 8, now() - interval '40 days')
  RETURNING id INTO k;
  INSERT INTO kegiatan.penyetuju_kegiatan VALUES (k, 2, u_wadek2), (k, 1, u_dekan);
  INSERT INTO kegiatan.panitia (kegiatan_id, posisi_id, user_id, urutan) VALUES
    (k, p_ketua, u_dosen3, 0), (k, p_bendahara, u_tu, 1), (k, p_acara, u_dosen2, 2), (k, p_logistik, u_tendik1, 3);
  INSERT INTO kegiatan.rundown (kegiatan_id, tanggal, jam, kegiatan, keterangan, urutan) VALUES
    (k, hari - 14, '07:00', 'Persiapan pos pemeriksaan', '', 0),
    (k, hari - 14, '08:00', 'Pemeriksaan kesehatan warga', '', 1),
    (k, hari - 14, '12:00', 'Penyuluhan PHBS', '', 2);
  INSERT INTO kegiatan.anggaran (kegiatan_id, komponen, volume, harga_satuan, jumlah, urutan) VALUES
    (k, 'Obat-obatan', '1 paket', 3500000, 3500000, 0),
    (k, 'Transportasi', '2 unit', 1200000, 2400000, 1),
    (k, 'Konsumsi panitia', '25 orang', 40000, 1000000, 2);
  INSERT INTO kegiatan.persetujuan (kegiatan_id, tahap, tingkat, keputusan, oleh_id, waktu) VALUES
    (k, 'tor', NULL, 'diajukan', u_dosen3, now() - interval '38 days'),
    (k, 'tor', 2, 'setujui', u_wadek2, now() - interval '37 days'),
    (k, 'tor', 1, 'setujui', u_dekan, now() - interval '36 days'),
    (k, 'laporan', NULL, 'diajukan', u_dosen3, now() - interval '2 days');
  INSERT INTO inti.notifications (user_id, kind, title, body, link, modul, created_at) VALUES
    (u_wadek2, 'persetujuan', 'Menunggu persetujuan laporan: Bakti Sosial Kesehatan Desa Binaan',
     'Maya Puspita, S.Si., M.Biomed. mengajukan laporan kegiatan untuk Anda setujui.', '/dashboard/kegiatan/' || k, 'kegiatan', now() - interval '2 days');

  -- 4) Selesai --------------------------------------------------------------------
  INSERT INTO kegiatan.kegiatan (status, nama, tempat, mulai, jam_mulai, selesai, jam_selesai,
      pendahuluan, tujuan, bentuk_kegiatan, penutup, capaian, evaluasi, penutup_laporan, pengaju_id, versi, dibuat)
  VALUES ('selesai', 'Seminar Nasional Pendidikan Kedokteran', 'Gedung Dekanat Unisba',
      hari - 45, '08:00', hari - 45, '15:30', pendahuluan, tujuan, bentuk, penutup,
      '<p>Seminar dihadiri <strong>180 peserta</strong> dari 12 institusi pendidikan kedokteran.</p>',
      '<p>Durasi sesi tanya jawab perlu ditambah pada kegiatan berikutnya.</p>',
      '<p>Kegiatan berjalan lancar sesuai rencana.</p>', u_dosen1, 12, now() - interval '70 days')
  RETURNING id INTO k;
  INSERT INTO kegiatan.penyetuju_kegiatan VALUES (k, 3, u_kaunit), (k, 2, u_wadek1), (k, 1, u_dekan);
  INSERT INTO kegiatan.panitia (kegiatan_id, posisi_id, user_id, urutan) VALUES
    (k, p_ketua, u_dosen1, 0), (k, p_sekretaris, u_tendik2, 1), (k, p_acara, u_dosen2, 2), (k, p_humas, u_tendik1, 3);
  INSERT INTO kegiatan.rundown (kegiatan_id, tanggal, jam, kegiatan, keterangan, urutan) VALUES
    (k, hari - 45, '08:00', 'Registrasi', '', 0), (k, hari - 45, '09:00', 'Keynote speech', '', 1),
    (k, hari - 45, '13:00', 'Presentasi oral', '3 ruang paralel', 2);
  INSERT INTO kegiatan.anggaran (kegiatan_id, komponen, volume, harga_satuan, jumlah, urutan) VALUES
    (k, 'Sewa ruangan', '1 hari', 5000000, 5000000, 0), (k, 'Konsumsi', '200 orang', 60000, 12000000, 1);
  INSERT INTO kegiatan.persetujuan (kegiatan_id, tahap, tingkat, keputusan, oleh_id, waktu) VALUES
    (k, 'tor', NULL, 'diajukan', u_dosen1, now() - interval '68 days'),
    (k, 'tor', 3, 'setujui', u_kaunit, now() - interval '67 days'),
    (k, 'tor', 2, 'setujui', u_wadek1, now() - interval '66 days'),
    (k, 'tor', 1, 'setujui', u_dekan, now() - interval '65 days'),
    (k, 'laporan', NULL, 'diajukan', u_dosen1, now() - interval '40 days'),
    (k, 'laporan', 3, 'setujui', u_kaunit, now() - interval '39 days'),
    (k, 'laporan', 2, 'setujui', u_wadek1, now() - interval '38 days'),
    (k, 'laporan', 1, 'setujui', u_dekan, now() - interval '37 days');

  -- 5) Revisi TOR (Wakil Dekan memilih "hanya saya") -----------------------------
  INSERT INTO kegiatan.kegiatan (status, nama, tempat, mulai, jam_mulai, selesai, jam_selesai,
      pendahuluan, tujuan, bentuk_kegiatan, penutup, pengaju_id, revisi_kembali_ke_tingkat, versi, dibuat)
  VALUES ('revisi_tor', 'Kuliah Umum Etika Kedokteran di Era AI', 'Aula Utama Unisba',
      hari + 30, '09:00', hari + 30, '12:00', pendahuluan, tujuan, bentuk, penutup, u_dosen1, 2, 5, now() - interval '6 days')
  RETURNING id INTO k;
  INSERT INTO kegiatan.penyetuju_kegiatan VALUES (k, 3, u_kaunit), (k, 2, u_wadek1), (k, 1, u_dekan);
  INSERT INTO kegiatan.panitia (kegiatan_id, posisi_id, user_id, urutan) VALUES
    (k, p_ketua, u_dosen1, 0), (k, p_konsumsi, u_tendik2, 1);
  INSERT INTO kegiatan.rundown (kegiatan_id, tanggal, jam, kegiatan, keterangan, urutan) VALUES
    (k, hari + 30, '09:00', 'Kuliah umum', 'Narasumber tamu', 0), (k, hari + 30, '11:00', 'Diskusi', '', 1);
  INSERT INTO kegiatan.anggaran (kegiatan_id, komponen, volume, harga_satuan, jumlah, urutan) VALUES
    (k, 'Honor narasumber', '1 orang', 3000000, 3000000, 0), (k, 'Konsumsi', '150 orang', 35000, 5250000, 1);
  INSERT INTO kegiatan.persetujuan (kegiatan_id, tahap, tingkat, keputusan, catatan, kembali_ke, oleh_id, waktu) VALUES
    (k, 'tor', NULL, 'diajukan', '', NULL, u_dosen1, now() - interval '5 days'),
    (k, 'tor', 3, 'setujui', '', NULL, u_kaunit, now() - interval '4 days'),
    (k, 'tor', 2, 'revisi', 'Mohon RAB konsumsi disesuaikan dengan standar biaya fakultas dan tambahkan seksi dokumentasi pada susunan panitia.', 'saya', u_wadek1, now() - interval '3 days');
  INSERT INTO inti.notifications (user_id, kind, title, body, link, modul, created_at) VALUES
    (u_dosen1, 'peringatan', 'Perlu revisi TOR: Kuliah Umum Etika Kedokteran di Era AI',
     'Dr. Ratna Sari Dewi, dr., M.Kes. meminta revisi: Mohon RAB konsumsi disesuaikan dengan standar biaya fakultas.',
     '/dashboard/kegiatan/' || k, 'kegiatan', now() - interval '3 days');

  -- 6) Draf -----------------------------------------------------------------------
  INSERT INTO kegiatan.kegiatan (status, nama, tempat, mulai, jam_mulai, selesai, jam_selesai,
      pendahuluan, tujuan, bentuk_kegiatan, penutup, pengaju_id, versi, dibuat)
  VALUES ('draf', 'Lomba Karya Tulis Ilmiah Mahasiswa', 'Ruang Sidang FK Unisba',
      hari + 45, '08:00', hari + 46, '16:00', pendahuluan, '', '', '', u_dosen1, 1, now() - interval '1 day')
  RETURNING id INTO k;
  INSERT INTO kegiatan.penyetuju_kegiatan VALUES (k, 2, u_wadek3);
  INSERT INTO kegiatan.panitia (kegiatan_id, posisi_id, user_id, urutan) VALUES (k, p_ketua, u_dosen1, 0);
  INSERT INTO kegiatan.rundown (kegiatan_id, tanggal, jam, kegiatan, keterangan, urutan) VALUES
    (k, hari + 45, '08:00', 'Pembukaan', '', 0);

  -- 7) Disetujui, perlu laporan (ketua: tendik1) ----------------------------------
  INSERT INTO kegiatan.kegiatan (status, nama, tempat, mulai, jam_mulai, selesai, jam_selesai,
      pendahuluan, tujuan, bentuk_kegiatan, penutup, pengaju_id, versi, dibuat)
  VALUES ('disetujui', 'Pelatihan Bantuan Hidup Dasar untuk Tenaga Kependidikan', 'Skills Lab Lt. 2 FK Unisba',
      hari - 3, '08:00', hari - 3, '14:00', pendahuluan, tujuan, bentuk, penutup, u_tendik1, 6, now() - interval '25 days')
  RETURNING id INTO k;
  INSERT INTO kegiatan.penyetuju_kegiatan VALUES (k, 2, u_wadek2), (k, 1, u_dekan);
  INSERT INTO kegiatan.panitia (kegiatan_id, posisi_id, user_id, urutan) VALUES
    (k, p_ketua, u_tendik1, 0), (k, p_sekretaris, u_tendik2, 1), (k, p_acara, u_dosen3, 2);
  INSERT INTO kegiatan.rundown (kegiatan_id, tanggal, jam, kegiatan, keterangan, urutan) VALUES
    (k, hari - 3, '08:00', 'Teori BHD', '', 0), (k, hari - 3, '10:00', 'Praktik RJP dengan manekin', '', 1);
  INSERT INTO kegiatan.anggaran (kegiatan_id, komponen, volume, harga_satuan, jumlah, urutan) VALUES
    (k, 'Konsumsi', '40 orang', 50000, 2000000, 0), (k, 'Bahan habis pakai', '1 paket', 750000, 750000, 1);
  INSERT INTO kegiatan.persetujuan (kegiatan_id, tahap, tingkat, keputusan, oleh_id, waktu) VALUES
    (k, 'tor', NULL, 'diajukan', u_tendik1, now() - interval '24 days'),
    (k, 'tor', 2, 'setujui', u_wadek2, now() - interval '23 days'),
    (k, 'tor', 1, 'setujui', u_dekan, now() - interval '22 days');
  INSERT INTO inti.notifications (user_id, kind, title, body, link, modul, created_at) VALUES
    (u_tendik1, 'berhasil', 'TOR disetujui: Pelatihan Bantuan Hidup Dasar untuk Tenaga Kependidikan',
     'TOR kegiatan telah disetujui penuh. Setelah kegiatan selesai, jangan lupa mengisi laporan.',
     '/dashboard/kegiatan/' || k, 'kegiatan', now() - interval '22 days');

  RAISE NOTICE 'Data demo eKegiatan berhasil dibuat.';
END $$;
