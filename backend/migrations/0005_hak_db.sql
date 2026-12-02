-- Hak peran runtime `kegiatan_app`: DML saja
GRANT USAGE ON SCHEMA kegiatan TO kegiatan_app;
GRANT SELECT, INSERT, UPDATE, DELETE ON ALL TABLES IN SCHEMA kegiatan TO kegiatan_app;
GRANT USAGE, SELECT ON ALL SEQUENCES IN SCHEMA kegiatan TO kegiatan_app;
ALTER DEFAULT PRIVILEGES IN SCHEMA kegiatan GRANT SELECT, INSERT, UPDATE, DELETE ON TABLES TO kegiatan_app;
ALTER DEFAULT PRIVILEGES IN SCHEMA kegiatan GRANT USAGE, SELECT ON SEQUENCES TO kegiatan_app;

-- Riwayat persetujuan append-only
REVOKE UPDATE, DELETE ON kegiatan.persetujuan FROM kegiatan_app;
-- Tabel migrasi hanya untuk pemilik
REVOKE ALL ON kegiatan._sqlx_migrations FROM kegiatan_app;

-- View & tabel inti yang dipakai (USAGE pada skema inti diberikan PSITEK / inti-tiruan.sql)
GRANT SELECT ON inti.pengguna_publik, inti.izin_pengguna, inti.peran_pengguna,
                inti.jabatan_pengguna TO kegiatan_app;
GRANT SELECT ON inti.menus, inti.menu_permissions, inti.permissions, inti.dictionary TO kegiatan_app;
GRANT SELECT, INSERT, UPDATE, DELETE ON inti.notifications TO kegiatan_app;
GRANT INSERT ON inti.audit_log TO kegiatan_app;
GRANT USAGE ON SEQUENCE inti.audit_log_id_seq TO kegiatan_app;
