-- Pendaftaran modul ke inti fk-apps (idempoten)
INSERT INTO inti.modul (kode, nama, deskripsi, ikon, warna, base_path, izin_buka, endpoint_lencana, urutan)
VALUES ('kegiatan', 'eKegiatan', 'Pengajuan TOR, persetujuan, SK, dan laporan kegiatan fakultas',
        'CalendarCheck', '#00A76F', '/kegiatan', 'kegiatan:buka', NULL, 60)
ON CONFLICT (kode) DO UPDATE SET base_path = EXCLUDED.base_path, izin_buka = EXCLUDED.izin_buka, updated_at = now();

INSERT INTO inti.dictionary (key, id_text, en_text, category) VALUES
  ('modul.kegiatan.nama', 'eKegiatan', 'eActivity', 'portal'),
  ('modul.kegiatan.deskripsi', 'Pengajuan TOR, persetujuan, SK, dan laporan kegiatan fakultas',
   'Activity proposals, approvals, committee decrees and reports', 'portal')
ON CONFLICT (key) DO NOTHING;

INSERT INTO inti.permissions (name, resource, action, description, modul) VALUES
  ('kegiatan:buka',    'kegiatan', 'buka',    'Membuka modul eKegiatan dan melihat kegiatan yang melibatkan dirinya', 'kegiatan'),
  ('kegiatan:ajukan',  'kegiatan', 'ajukan',  'Membuat dan mengajukan TOR, mengisi laporan, mengunggah SK & lampiran', 'kegiatan'),
  ('kegiatan:setujui', 'kegiatan', 'setujui', 'Dapat ditunjuk sebagai penyetuju TOR dan laporan kegiatan', 'kegiatan'),
  ('kegiatan:pantau',  'kegiatan', 'pantau',  'Melihat semua kegiatan, RAB, rekap, dan beban kepanitiaan', 'kegiatan'),
  ('kegiatan:kelola',  'kegiatan', 'kelola',  'Mengelola posisi panitia, jenjang penyetuju, dan batas beban', 'kegiatan')
ON CONFLICT (name) DO UPDATE SET modul = EXCLUDED.modul;

INSERT INTO inti.roles (name, description, is_system) VALUES
  ('pengelola_kegiatan', 'Pengelola modul eKegiatan (staf dekanat/TU)', true)
ON CONFLICT (name) DO NOTHING;

INSERT INTO inti.role_permissions (role_id, permission_id)
SELECT r.id, p.id FROM (VALUES
  ('super_admin', 'kegiatan:buka'), ('super_admin', 'kegiatan:ajukan'), ('super_admin', 'kegiatan:setujui'),
  ('super_admin', 'kegiatan:pantau'), ('super_admin', 'kegiatan:kelola'),
  ('admin', 'kegiatan:buka'), ('admin', 'kegiatan:ajukan'), ('admin', 'kegiatan:setujui'),
  ('admin', 'kegiatan:pantau'), ('admin', 'kegiatan:kelola'),
  ('pelaksana', 'kegiatan:buka'), ('pelaksana', 'kegiatan:ajukan'),
  ('pimpinan', 'kegiatan:buka'), ('pimpinan', 'kegiatan:ajukan'), ('pimpinan', 'kegiatan:setujui'),
  ('pimpinan', 'kegiatan:pantau'),
  ('pengelola_kegiatan', 'kegiatan:buka'), ('pengelola_kegiatan', 'kegiatan:pantau'),
  ('pengelola_kegiatan', 'kegiatan:kelola')
) v(peran, izin)
JOIN inti.roles r ON r.name = v.peran
JOIN inti.permissions p ON p.name = v.izin
ON CONFLICT DO NOTHING;
