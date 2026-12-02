-- =====================================================================
-- Skema `inti` TIRUAN untuk pengembangan lokal & CI modul eKegiatan.
-- Bentuk kolom mengikuti kontrak fk-apps (lihat PROMPT §3–§5).
-- SEMUA DATA DI SINI FIKTIF. Jangan dipakai di produksi.
--
-- Jalankan sebagai superuser pada basis data kosong:
--   psql -v ON_ERROR_STOP=1 -d kegiatan_dev -f dev/inti-tiruan.sql
-- =====================================================================

CREATE EXTENSION IF NOT EXISTS pgcrypto;

-- ---------- Peran basis data modul ----------
DO $$
BEGIN
  IF NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'kegiatan_owner') THEN
    CREATE ROLE kegiatan_owner LOGIN PASSWORD 'dev_owner_sandi';
  END IF;
  IF NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'kegiatan_app') THEN
    CREATE ROLE kegiatan_app LOGIN PASSWORD 'dev_app_sandi';
  END IF;
  IF NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'inti_tiruan') THEN
    CREATE ROLE inti_tiruan LOGIN PASSWORD 'dev_inti_sandi';
  END IF;
END $$;

DROP SCHEMA IF EXISTS kegiatan CASCADE;
DROP SCHEMA IF EXISTS inti CASCADE;
CREATE SCHEMA inti;

-- ---------- Pengguna ----------
CREATE TABLE inti.users (
  id                 uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  nik                text,
  username           text NOT NULL UNIQUE,
  email              text,
  nama               text NOT NULL,
  avatar_url         text,
  is_active          boolean NOT NULL DEFAULT true,
  sumber_kredensial  text NOT NULL DEFAULT 'lokal',
  status             text NOT NULL DEFAULT 'aktif',
  wajib_ganti_sandi  boolean NOT NULL DEFAULT false,
  password_hash      text,                       -- TIDAK BOLEH dibaca modul
  created_at         timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE inti.user_mahasiswa (
  user_id  uuid PRIMARY KEY REFERENCES inti.users(id) ON DELETE CASCADE,
  npm      text NOT NULL,
  angkatan int,
  prodi    text
);

CREATE TABLE inti.roles (
  id          uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  name        text NOT NULL UNIQUE,
  description text,
  is_system   boolean NOT NULL DEFAULT false
);

CREATE TABLE inti.permissions (
  id          uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  name        text NOT NULL UNIQUE,
  resource    text NOT NULL,
  action      text NOT NULL,
  description text,
  modul       text
);

CREATE TABLE inti.user_roles (
  user_id uuid REFERENCES inti.users(id) ON DELETE CASCADE,
  role_id uuid REFERENCES inti.roles(id) ON DELETE CASCADE,
  PRIMARY KEY (user_id, role_id)
);

CREATE TABLE inti.role_permissions (
  role_id       uuid REFERENCES inti.roles(id) ON DELETE CASCADE,
  permission_id uuid REFERENCES inti.permissions(id) ON DELETE CASCADE,
  PRIMARY KEY (role_id, permission_id)
);

CREATE TABLE inti.jabatan (
  kode   text PRIMARY KEY,
  nama   text NOT NULL,
  urutan int  NOT NULL DEFAULT 100
);

CREATE TABLE inti.user_jabatan (
  user_id uuid REFERENCES inti.users(id) ON DELETE CASCADE,
  kode    text REFERENCES inti.jabatan(kode) ON DELETE CASCADE,
  PRIMARY KEY (user_id, kode)
);

-- ---------- Modul, kamus, menu ----------
CREATE TABLE inti.modul (
  kode             text PRIMARY KEY,
  nama             text NOT NULL,
  deskripsi        text,
  ikon             text,
  warna            text,
  base_path        text NOT NULL,
  izin_buka        text,
  endpoint_lencana text,
  urutan           int NOT NULL DEFAULT 100,
  created_at       timestamptz NOT NULL DEFAULT now(),
  updated_at       timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE inti.dictionary (
  key      text PRIMARY KEY,
  id_text  text NOT NULL,
  en_text  text,
  category text
);

CREATE TABLE inti.menus (
  id         uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  label_key  text NOT NULL,
  parent_id  uuid REFERENCES inti.menus(id) ON DELETE CASCADE,
  path       text,
  icon       text,
  sort_order int NOT NULL DEFAULT 0,
  is_active  boolean NOT NULL DEFAULT true,
  modul      text NOT NULL DEFAULT 'portal'
);

CREATE TABLE inti.menu_permissions (
  menu_id       uuid REFERENCES inti.menus(id) ON DELETE CASCADE,
  permission_id uuid REFERENCES inti.permissions(id) ON DELETE CASCADE,
  PRIMARY KEY (menu_id, permission_id)
);

-- ---------- Audit & notifikasi ----------
CREATE TABLE inti.audit_log (
  id          bigserial PRIMARY KEY,
  user_id     uuid,
  username    text,
  action      text NOT NULL,
  resource    text,
  resource_id text,
  summary     text,
  metadata    jsonb,
  ip          text,
  created_at  timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE inti.notifications (
  id         uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  user_id    uuid NOT NULL REFERENCES inti.users(id) ON DELETE CASCADE,
  kind       text NOT NULL DEFAULT 'info',
  title      varchar(160) NOT NULL,
  body       text,
  link       varchar(512),
  modul      text NOT NULL DEFAULT 'esurat',   -- sengaja: modul WAJIB mengisi kolom ini
  is_read    boolean NOT NULL DEFAULT false,
  read_at    timestamptz,
  created_at timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX ON inti.notifications (user_id, modul, created_at DESC);

-- ---------- View yang boleh dibaca modul ----------
CREATE VIEW inti.pengguna_publik AS
  SELECT id, nik, username, email, nama, avatar_url, is_active,
         sumber_kredensial, status, wajib_ganti_sandi
  FROM inti.users;

CREATE VIEW inti.izin_pengguna AS
  SELECT DISTINCT ur.user_id, p.name AS izin
  FROM inti.user_roles ur
  JOIN inti.role_permissions rp ON rp.role_id = ur.role_id
  JOIN inti.permissions p ON p.id = rp.permission_id;

CREATE VIEW inti.peran_pengguna AS
  SELECT ur.user_id, r.name AS peran
  FROM inti.user_roles ur JOIN inti.roles r ON r.id = ur.role_id;

CREATE VIEW inti.jabatan_pengguna AS
  SELECT uj.user_id, j.kode, j.nama, j.urutan
  FROM inti.user_jabatan uj JOIN inti.jabatan j ON j.kode = uj.kode;

-- ---------- Hak akses ----------
GRANT USAGE ON SCHEMA inti TO kegiatan_owner, kegiatan_app, inti_tiruan;
-- pemilik modul mendaftarkan modul/izin/menu saat migrasi
GRANT SELECT, INSERT, UPDATE ON inti.modul, inti.dictionary, inti.permissions, inti.roles,
      inti.role_permissions, inti.menus, inti.menu_permissions TO kegiatan_owner;
GRANT DELETE ON inti.menus, inti.menu_permissions, inti.role_permissions TO kegiatan_owner;
GRANT SELECT ON inti.pengguna_publik, inti.izin_pengguna, inti.peran_pengguna,
      inti.jabatan_pengguna, inti.user_mahasiswa TO kegiatan_owner WITH GRANT OPTION;
GRANT SELECT ON inti.menus, inti.menu_permissions, inti.permissions, inti.dictionary
      TO kegiatan_owner WITH GRANT OPTION;
GRANT SELECT, INSERT, UPDATE, DELETE ON inti.notifications TO kegiatan_owner WITH GRANT OPTION;
GRANT INSERT ON inti.audit_log TO kegiatan_owner WITH GRANT OPTION;
GRANT USAGE ON SEQUENCE inti.audit_log_id_seq TO kegiatan_owner WITH GRANT OPTION;
-- server login tiruan
GRANT SELECT ON ALL TABLES IN SCHEMA inti TO inti_tiruan;

-- Skema modul dimiliki peran pemilik (di fk-apps dibuat PSITEK saat /tambah-modul)
CREATE SCHEMA kegiatan AUTHORIZATION kegiatan_owner;
GRANT USAGE ON SCHEMA kegiatan TO kegiatan_app;
ALTER ROLE kegiatan_owner SET search_path = kegiatan, inti;
ALTER ROLE kegiatan_app   SET search_path = kegiatan, inti;

-- ---------- Peran sistem ----------
INSERT INTO inti.roles (name, description, is_system) VALUES
  ('super_admin', 'Super admin',        true),
  ('admin',       'Admin fakultas',     true),
  ('pelaksana',   'Pegawai pelaksana',  true),
  ('pimpinan',    'Pimpinan fakultas',  true),
  ('mahasiswa',   'Mahasiswa',          true);

-- ---------- Jabatan ----------
INSERT INTO inti.jabatan (kode, nama, urutan) VALUES
  ('dekan',            'Dekan',                                  1),
  ('wadek1',           'Wakil Dekan I',                          2),
  ('wadek2',           'Wakil Dekan II',                         3),
  ('wadek3',           'Wakil Dekan III',                        4),
  ('kaprodi_pd',       'Ketua Program Studi Pendidikan Dokter', 10),
  ('kaunit_meu',       'Ketua Unit Medical Education Unit',     11),
  ('kaunit_publikasi', 'Ketua Unit Publikasi',                  12);

-- ---------- Akun contoh (FIKTIF) ----------
INSERT INTO inti.users (id, nik, username, email, nama, sumber_kredensial) VALUES
  ('00000000-0000-4000-8000-000000000001', NULL,      'admin',    'admin@contoh.test',   'Admin Portal',                               'lokal'),
  ('00000000-0000-4000-8000-000000000002', 'D900001', 'dekan',    'dekan@contoh.test',   'Prof. Dr. Hendra Wiratama, dr., Sp.PD.',     'pegawai'),
  ('00000000-0000-4000-8000-000000000003', 'D900002', 'wadek1',   'wadek1@contoh.test',  'Dr. Ratna Sari Dewi, dr., M.Kes.',           'pegawai'),
  ('00000000-0000-4000-8000-000000000004', 'D900003', 'wadek2',   'wadek2@contoh.test',  'Dr. Bambang Kurnia, dr., Sp.A.',             'pegawai'),
  ('00000000-0000-4000-8000-000000000005', 'D900004', 'wadek3',   'wadek3@contoh.test',  'Dr. Siti Nurhaliza, dr., M.Pd.Ked.',         'pegawai'),
  ('00000000-0000-4000-8000-000000000006', 'D900005', 'kaunit',   'kaunit@contoh.test',  'Dewi Lestari, dr., M.Med.Ed.',               'pegawai'),
  ('00000000-0000-4000-8000-000000000007', 'D900006', 'kaprodi',  'kaprodi@contoh.test', 'Agus Setiawan, dr., Sp.OG.',                 'pegawai'),
  ('00000000-0000-4000-8000-000000000008', 'D900007', 'dosen1',   'dosen1@contoh.test',  'Rina Marlina, dr., M.Kes.',                  'pegawai'),
  ('00000000-0000-4000-8000-000000000009', 'D900008', 'dosen2',   'dosen2@contoh.test',  'Fajar Nugraha, dr., Sp.JP.',                 'pegawai'),
  ('00000000-0000-4000-8000-00000000000a', 'D900009', 'dosen3',   'dosen3@contoh.test',  'Maya Puspita, S.Si., M.Biomed.',             'pegawai'),
  ('00000000-0000-4000-8000-00000000000b', 'T900001', 'tendik1',  'tendik1@contoh.test', 'Yusuf Ramadhan, S.Kom.',                     'pegawai'),
  ('00000000-0000-4000-8000-00000000000c', 'T900002', 'tendik2',  'tendik2@contoh.test', 'Lina Herlina, A.Md.',                        'pegawai'),
  ('00000000-0000-4000-8000-00000000000d', 'T900003', 'tu',       'tu@contoh.test',      'Dedi Kurniawan, S.E.',                       'pegawai'),
  ('00000000-0000-4000-8000-00000000000e', NULL,      '10100099', 'mhs@contoh.test',     'Budi Mahasiswa',                             'mahasiswa');

INSERT INTO inti.user_mahasiswa (user_id, npm, angkatan, prodi) VALUES
  ('00000000-0000-4000-8000-00000000000e', '10100099', 2024, 'Pendidikan Dokter');

INSERT INTO inti.user_jabatan (user_id, kode) VALUES
  ('00000000-0000-4000-8000-000000000002', 'dekan'),
  ('00000000-0000-4000-8000-000000000003', 'wadek1'),
  ('00000000-0000-4000-8000-000000000004', 'wadek2'),
  ('00000000-0000-4000-8000-000000000005', 'wadek3'),
  ('00000000-0000-4000-8000-000000000006', 'kaunit_meu'),
  ('00000000-0000-4000-8000-000000000007', 'kaprodi_pd');

INSERT INTO inti.user_roles (user_id, role_id)
SELECT u.id, r.id FROM (VALUES
  ('admin', 'super_admin'),
  ('dekan', 'pimpinan'), ('wadek1', 'pimpinan'), ('wadek2', 'pimpinan'), ('wadek3', 'pimpinan'),
  ('kaunit', 'pimpinan'), ('kaprodi', 'pimpinan'),
  ('dekan', 'pelaksana'), ('wadek1', 'pelaksana'), ('wadek2', 'pelaksana'), ('wadek3', 'pelaksana'),
  ('kaunit', 'pelaksana'), ('kaprodi', 'pelaksana'),
  ('dosen1', 'pelaksana'), ('dosen2', 'pelaksana'), ('dosen3', 'pelaksana'),
  ('tendik1', 'pelaksana'), ('tendik2', 'pelaksana'), ('tu', 'pelaksana'),
  ('10100099', 'mahasiswa')
) v(username, peran)
JOIN inti.users u ON u.username = v.username
JOIN inti.roles r ON r.name = v.peran;
-- Peran modul `pengelola_kegiatan` untuk akun `tu` diberikan oleh dev/inti-tiruan-pasca-migrasi.sql
-- (perannya baru ada setelah migrasi modul berjalan).
