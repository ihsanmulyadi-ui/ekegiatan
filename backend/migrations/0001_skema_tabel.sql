-- Skema & tabel modul eKegiatan. Skema `kegiatan` dibuat oleh PSITEK / dev/inti-tiruan.sql
-- (backend juga menjalankan CREATE SCHEMA IF NOT EXISTS sebelum migrasi).

CREATE TABLE kegiatan.posisi (
  id      uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  nama    text NOT NULL UNIQUE CHECK (length(nama) BETWEEN 1 AND 80),
  urutan  int  NOT NULL DEFAULT 100,
  aktif   boolean NOT NULL DEFAULT true,
  sistem  boolean NOT NULL DEFAULT false,
  dibuat  timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE kegiatan.jenjang_penyetuju (
  kode_jabatan text PRIMARY KEY,
  tingkat      smallint NOT NULL CHECK (tingkat BETWEEN 1 AND 3)
);

CREATE TABLE kegiatan.batas_beban (
  user_id    uuid PRIMARY KEY,
  batas      smallint NOT NULL CHECK (batas BETWEEN 0 AND 100),
  diperbarui timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE kegiatan.pengaturan (
  kunci text PRIMARY KEY,
  nilai jsonb NOT NULL
);

CREATE TABLE kegiatan.kegiatan (
  id               uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  versi            int  NOT NULL DEFAULT 1,
  status           text NOT NULL DEFAULT 'draf' CHECK (status IN
                     ('draf','menunggu_tor','revisi_tor','ditolak','disetujui',
                      'menunggu_laporan','revisi_laporan','selesai','dibatalkan')),
  nama             text NOT NULL CHECK (length(nama) BETWEEN 1 AND 200),
  tempat           text NOT NULL CHECK (length(tempat) BETWEEN 1 AND 200),
  mulai            date NOT NULL,
  jam_mulai        text NOT NULL CHECK (jam_mulai ~ '^([01][0-9]|2[0-3]):[0-5][0-9]$'),
  selesai          date NOT NULL,
  jam_selesai      text NOT NULL CHECK (jam_selesai ~ '^([01][0-9]|2[0-3]):[0-5][0-9]$'),
  pendahuluan      text NOT NULL DEFAULT '',
  tujuan           text NOT NULL DEFAULT '',
  bentuk_kegiatan  text NOT NULL DEFAULT '',
  penutup          text NOT NULL DEFAULT '',
  capaian          text NOT NULL DEFAULT '',
  evaluasi         text NOT NULL DEFAULT '',
  penutup_laporan  text NOT NULL DEFAULT '',
  pengaju_id       uuid NOT NULL,
  menunggu_tahap   text CHECK (menunggu_tahap IN ('tor','laporan')),
  menunggu_tingkat smallint CHECK (menunggu_tingkat BETWEEN 1 AND 3),
  revisi_kembali_ke_tingkat smallint CHECK (revisi_kembali_ke_tingkat BETWEEN 1 AND 3),
  alasan_batal     text,
  dibuat           timestamptz NOT NULL DEFAULT now(),
  diperbarui       timestamptz NOT NULL DEFAULT now(),
  CHECK (selesai >= mulai)
);
CREATE INDEX kegiatan_status_idx  ON kegiatan.kegiatan (status);
CREATE INDEX kegiatan_pengaju_idx ON kegiatan.kegiatan (pengaju_id);
CREATE INDEX kegiatan_mulai_idx   ON kegiatan.kegiatan (mulai DESC);

CREATE TABLE kegiatan.penyetuju_kegiatan (
  kegiatan_id uuid NOT NULL REFERENCES kegiatan.kegiatan(id) ON DELETE CASCADE,
  tingkat     smallint NOT NULL CHECK (tingkat BETWEEN 1 AND 3),
  user_id     uuid NOT NULL,
  PRIMARY KEY (kegiatan_id, tingkat)
);
CREATE INDEX penyetuju_user_idx ON kegiatan.penyetuju_kegiatan (user_id);

CREATE TABLE kegiatan.panitia (
  id          uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  kegiatan_id uuid NOT NULL REFERENCES kegiatan.kegiatan(id) ON DELETE CASCADE,
  posisi_id   uuid NOT NULL REFERENCES kegiatan.posisi(id),
  user_id     uuid NOT NULL,
  urutan      int  NOT NULL DEFAULT 0,
  UNIQUE (kegiatan_id, posisi_id, user_id)
);
CREATE INDEX panitia_user_idx ON kegiatan.panitia (user_id);

CREATE TABLE kegiatan.rundown (
  id          uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  kegiatan_id uuid NOT NULL REFERENCES kegiatan.kegiatan(id) ON DELETE CASCADE,
  tanggal     date NOT NULL,
  jam         text NOT NULL CHECK (jam ~ '^([01][0-9]|2[0-3]):[0-5][0-9]$'),
  kegiatan    text NOT NULL CHECK (length(kegiatan) BETWEEN 1 AND 300),
  keterangan  text NOT NULL DEFAULT '',
  urutan      int  NOT NULL DEFAULT 0
);
CREATE INDEX rundown_kegiatan_idx ON kegiatan.rundown (kegiatan_id);

CREATE TABLE kegiatan.anggaran (
  id           uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  kegiatan_id  uuid NOT NULL REFERENCES kegiatan.kegiatan(id) ON DELETE CASCADE,
  komponen     text NOT NULL CHECK (length(komponen) BETWEEN 1 AND 300),
  volume       text NOT NULL DEFAULT '',
  harga_satuan bigint NOT NULL CHECK (harga_satuan >= 0),
  jumlah       bigint NOT NULL CHECK (jumlah >= 0),
  urutan       int NOT NULL DEFAULT 0
);
CREATE INDEX anggaran_kegiatan_idx ON kegiatan.anggaran (kegiatan_id);

-- Riwayat persetujuan: append-only (UPDATE/DELETE dicabut dari peran aplikasi di 0005)
CREATE TABLE kegiatan.persetujuan (
  id          uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  kegiatan_id uuid NOT NULL REFERENCES kegiatan.kegiatan(id) ON DELETE CASCADE,
  tahap       text NOT NULL CHECK (tahap IN ('tor','laporan')),
  tingkat     smallint CHECK (tingkat BETWEEN 1 AND 3),
  keputusan   text NOT NULL CHECK (keputusan IN ('diajukan','setujui','revisi','tolak','dibatalkan')),
  catatan     text NOT NULL DEFAULT '',
  kembali_ke  text CHECK (kembali_ke IN ('saya','bawah')),
  oleh_id     uuid NOT NULL,
  waktu       timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX persetujuan_kegiatan_idx ON kegiatan.persetujuan (kegiatan_id, waktu);

CREATE TABLE kegiatan.berkas (
  id            uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  kegiatan_id   uuid NOT NULL REFERENCES kegiatan.kegiatan(id) ON DELETE CASCADE,
  jenis         text NOT NULL CHECK (jenis IN ('lampiran_tor','lampiran_laporan','sk')),
  nama_asli     text NOT NULL,
  nama_simpan   text NOT NULL UNIQUE,
  mime          text NOT NULL,
  ukuran        bigint NOT NULL,
  sha256        text NOT NULL,
  pengunggah_id uuid NOT NULL,
  diunggah      timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX berkas_kegiatan_idx ON kegiatan.berkas (kegiatan_id);
