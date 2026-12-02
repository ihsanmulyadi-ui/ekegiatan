"use client";

import { Send } from "lucide-react";
import Link from "next/link";
import { useParams, useRouter } from "next/navigation";
import { useState } from "react";
import { DaftarBerkas } from "@/components/berkas";
import { EditorTeksKaya } from "@/components/teks-kaya";
import { Judul, Kartu, Kolom, Memuat, Pesan, Tombol } from "@/components/ui";
import { api, GalatApi, pesanGalat } from "@/lib/api";
import { useData } from "@/lib/gunakan-data";
import type { KegiatanDetail } from "@/lib/types";

export default function IsiLaporan() {
  const { id } = useParams<{ id: string }>();
  const { data: k, setData, galat, memuat, muatUlang } = useData<KegiatanDetail>(`/api/kegiatan/${id}`);
  if (memuat) return <Memuat />;
  if (galat || !k) return <Pesan>{galat ?? "Kegiatan tidak ditemukan."}</Pesan>;
  if (!k.aksi.includes("isi_laporan")) {
    return <Pesan jenis="peringatan">Laporan belum atau tidak lagi bisa diisi untuk kegiatan ini. <Link className="underline" href={`/dashboard/kegiatan/${k.id}`}>Kembali</Link></Pesan>;
  }
  return <FormLaporan k={k} setData={setData} muatUlang={muatUlang} />;
}

function FormLaporan({ k, setData, muatUlang }: { k: KegiatanDetail; setData: (d: KegiatanDetail) => void; muatUlang: () => void }) {
  const router = useRouter();
  const [capaian, setCapaian] = useState(k.laporan.capaian);
  const [evaluasi, setEvaluasi] = useState(k.laporan.evaluasi);
  const [penutup, setPenutup] = useState(k.laporan.penutup_laporan);
  const [salah, setSalah] = useState<Record<string, string>>({});
  const [pesan, setPesan] = useState<{ jenis: "galat" | "berhasil"; teks: string } | null>(null);
  const [proses, setProses] = useState<"" | "simpan" | "ajukan">("");

  const simpan = async (lanjutAjukan: boolean) => {
    setProses(lanjutAjukan ? "ajukan" : "simpan");
    setPesan(null);
    setSalah({});
    try {
      let d = await api.put<KegiatanDetail>(`/api/kegiatan/${k.id}/laporan`, { capaian, evaluasi, penutup_laporan: penutup, versi: k.versi });
      setData(d);
      if (lanjutAjukan) {
        d = await api.post<KegiatanDetail>(`/api/kegiatan/${k.id}/laporan/ajukan`, { versi: d.versi });
        router.push(`/dashboard/kegiatan/${d.id}`);
        return;
      }
      setPesan({ jenis: "berhasil", teks: "Laporan tersimpan sebagai draf." });
    } catch (e) {
      if (e instanceof GalatApi && e.details) setSalah(Object.fromEntries(Object.entries(e.details).map(([a, b]) => [a, String(b)])));
      setPesan({ jenis: "galat", teks: pesanGalat(e) });
    } finally {
      setProses("");
    }
  };

  return (
    <>
      <Judul sub={k.nama}>{k.status === "revisi_laporan" ? "Perbaiki laporan" : "Isi laporan kegiatan"}</Judul>
      <div className="space-y-4">
        {pesan && <Pesan jenis={pesan.jenis}>{pesan.teks}</Pesan>}
        {k.revisi?.tahap === "laporan" && (
          <Pesan jenis="peringatan"><strong>Catatan revisi dari {k.revisi.oleh.nama}:</strong> {k.revisi.catatan}</Pesan>
        )}
        <Kartu judul="Isi laporan">
          <div className="space-y-4">
            <Kolom label="Hasil / capaian kegiatan" wajib galat={salah.capaian}>
              {(id, d) => <EditorTeksKaya id={id} describedBy={d} nilai={capaian} ubah={setCapaian} salah={!!salah.capaian} />}
            </Kolom>
            <Kolom label="Evaluasi dan tindak lanjut" wajib galat={salah.evaluasi}>
              {(id, d) => <EditorTeksKaya id={id} describedBy={d} nilai={evaluasi} ubah={setEvaluasi} salah={!!salah.evaluasi} />}
            </Kolom>
            <Kolom label="Penutup" wajib galat={salah.penutup_laporan}>
              {(id, d) => <EditorTeksKaya id={id} describedBy={d} nilai={penutup} ubah={setPenutup} salah={!!salah.penutup_laporan} />}
            </Kolom>
          </div>
        </Kartu>
        <Kartu judul="Lampiran laporan">
          <DaftarBerkas kegiatanId={k.id} jenis="lampiran_laporan" label="Foto, daftar hadir, dll." berkas={k.berkas} bolehUnggah bolehHapus berubah={muatUlang} />
        </Kartu>
        <div className="flex flex-wrap justify-end gap-2">
          <Link href={`/dashboard/kegiatan/${k.id}`} className="rounded-lg border border-slate-300 bg-white px-3.5 py-2 text-sm font-medium text-slate-700 hover:bg-slate-50">Kembali</Link>
          <Tombol varian="kedua" memuat={proses === "simpan"} onClick={() => void simpan(false)}>Simpan draf</Tombol>
          <Tombol memuat={proses === "ajukan"} onClick={() => void simpan(true)}><Send className="size-4" aria-hidden /> Simpan &amp; ajukan laporan</Tombol>
        </div>
      </div>
    </>
  );
}
