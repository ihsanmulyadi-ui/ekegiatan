export interface Orang {
  id: string;
  nama: string;
  nik?: string | null;
}

export type Status =
  | "draf"
  | "menunggu_tor"
  | "revisi_tor"
  | "ditolak"
  | "disetujui"
  | "menunggu_laporan"
  | "revisi_laporan"
  | "selesai"
  | "dibatalkan";

export type Fase = "akan_berlangsung" | "berlangsung" | "perlu_laporan";

export interface Menunggu {
  tahap: "tor" | "laporan";
  tingkat: number;
  penyetuju: Orang | null;
}

export interface KegiatanRingkas {
  id: string;
  nama: string;
  tempat: string;
  mulai: string;
  jam_mulai: string;
  selesai: string;
  jam_selesai: string;
  status: Status;
  fase: Fase | null;
  menunggu: Menunggu | null;
  ketua: Orang | null;
  pengaju: Orang;
  sk_ada: boolean;
  diperbarui: string;
}

export interface Halaman<T> {
  data: T[];
  total: number;
  halaman: number;
  per_halaman: number;
}

export interface Berkas {
  id: string;
  jenis: "lampiran_tor" | "lampiran_laporan" | "sk";
  nama_asli: string;
  ukuran: number;
  mime: string;
  diunggah: string;
  pengunggah: Orang;
}

export type Aksi =
  | "ubah"
  | "ajukan"
  | "unggah_lampiran_tor"
  | "hapus"
  | "batalkan"
  | "setujui"
  | "revisi"
  | "tolak"
  | "isi_laporan"
  | "ajukan_laporan"
  | "unggah_lampiran_laporan"
  | "unggah_sk";

export interface KegiatanDetail {
  id: string;
  versi: number;
  status: Status;
  fase: Fase | null;
  nama: string;
  tempat: string;
  mulai: string;
  jam_mulai: string;
  selesai: string;
  jam_selesai: string;
  pendahuluan: string;
  tujuan: string;
  bentuk_kegiatan: string;
  penutup: string;
  pengaju: Orang;
  penyetuju: { tingkat: number; user: Orang; jabatan: string }[];
  menunggu: Menunggu | null;
  revisi: {
    oleh: Orang;
    tingkat: number | null;
    catatan: string;
    kembali_ke: "saya" | "bawah" | null;
    tahap: "tor" | "laporan";
  } | null;
  alasan_batal: string | null;
  panitia: { posisi: { id: string; nama: string; urutan: number }; user: Orang }[];
  rundown: { id: string; tanggal: string; jam: string; kegiatan: string; keterangan: string }[];
  anggaran: { id: string; komponen: string; volume: string; harga_satuan: number; jumlah: number }[];
  total_anggaran: number;
  laporan: { capaian: string; evaluasi: string; penutup_laporan: string };
  berkas: Berkas[];
  aksi: Aksi[];
  dibuat: string;
  diperbarui: string;
}

export interface Riwayat {
  id: string;
  tahap: "tor" | "laporan";
  tingkat: number | null;
  keputusan: "diajukan" | "setujui" | "revisi" | "tolak" | "dibatalkan";
  catatan: string;
  kembali_ke: "saya" | "bawah" | null;
  oleh: Orang;
  waktu: string;
}

export interface Posisi {
  id: string;
  nama: string;
  urutan: number;
  aktif: boolean;
  sistem: boolean;
}

export interface Kandidat {
  id: string;
  nama: string;
  jabatan: string;
}

export interface PegawaiRef {
  id: string;
  nama: string;
  nik: string | null;
  aktif_kegiatan: number;
  batas: number;
}
