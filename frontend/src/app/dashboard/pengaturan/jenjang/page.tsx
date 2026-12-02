"use client";

import { useState } from "react";
import { Judul, Kartu, Memuat, Pesan, Pilihan, Tombol } from "@/components/ui";
import { api, pesanGalat } from "@/lib/api";
import { useAuth } from "@/lib/auth-context";
import { useData } from "@/lib/gunakan-data";

interface Data {
  pemetaan: { kode_jabatan: string; tingkat: number }[];
  jabatan: { kode: string; nama: string; jumlah_pengguna: number }[];
}

export default function PengaturanJenjang() {
  const { punya } = useAuth();
  const { data, memuat, setData } = useData<Data>(punya("kegiatan:kelola") ? "/api/pengaturan/jenjang" : null);
  if (!punya("kegiatan:kelola")) return <Pesan>Anda tidak memiliki izin mengelola pengaturan.</Pesan>;
  if (memuat || !data) return <Memuat />;
  return <FormJenjang key={JSON.stringify(data.pemetaan)} data={data} setData={setData} />;
}

function FormJenjang({ data, setData }: { data: Data; setData: (d: Data) => void }) {
  const [peta, setPeta] = useState<Record<string, string>>(() =>
    Object.fromEntries(data.pemetaan.map((p) => [p.kode_jabatan, String(p.tingkat)])),
  );
  const [pesan, setPesan] = useState<{ jenis: "galat" | "berhasil"; teks: string } | null>(null);
  const [proses, setProses] = useState(false);
  const jumlahDekan = Object.values(peta).filter((t) => t === "1").length;

  return (
    <>
      <Judul sub="Tentukan jabatan fk-apps mana yang menjadi penyetuju pada tiap tingkat.">Jenjang penyetuju</Judul>
      <Kartu>
        <div className="mb-3 space-y-2">
          <Pesan jenis="info">
            Urutan persetujuan: <strong>Ketua Unit (tingkat 3, opsional)</strong> → <strong>Wakil Dekan (tingkat 2)</strong> → <strong>Dekan (tingkat 1)</strong>.
            Pemegang jabatan juga harus memiliki izin <code>kegiatan:setujui</code> (peran pimpinan) di Portal.
          </Pesan>
          {jumlahDekan !== 1 && <Pesan jenis="peringatan">Sebaiknya tepat satu jabatan dipetakan ke tingkat Dekan.</Pesan>}
          {pesan && <Pesan jenis={pesan.jenis}>{pesan.teks}</Pesan>}
        </div>
        <div className="overflow-x-auto">
          <table className="w-full min-w-[30rem] text-sm">
            <thead><tr className="border-b border-slate-200 text-left text-xs text-slate-500"><th className="py-2 font-medium">Jabatan</th><th className="py-2 font-medium">Kode</th><th className="py-2 font-medium">Pemegang</th><th className="w-52 py-2 font-medium">Tingkat penyetuju</th></tr></thead>
            <tbody>
              {data.jabatan.map((j) => (
                <tr key={j.kode} className="border-b border-slate-100">
                  <td className="py-2 pr-2">{j.nama}</td>
                  <td className="py-2 pr-2 font-mono text-xs text-slate-500">{j.kode}</td>
                  <td className="py-2 pr-2 text-slate-500">{j.jumlah_pengguna}</td>
                  <td className="py-2">
                    <Pilihan aria-label={`Tingkat untuk ${j.nama}`} value={peta[j.kode] ?? ""} onChange={(e) => setPeta({ ...peta, [j.kode]: e.target.value })}>
                      <option value="">— Bukan penyetuju —</option>
                      <option value="3">Tingkat 3 — Ketua Unit</option>
                      <option value="2">Tingkat 2 — Wakil Dekan</option>
                      <option value="1">Tingkat 1 — Dekan</option>
                    </Pilihan>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
        <div className="mt-4 flex justify-end">
          <Tombol
            memuat={proses}
            onClick={async () => {
              setProses(true);
              setPesan(null);
              try {
                const body = Object.entries(peta).filter(([, t]) => t).map(([kode_jabatan, t]) => ({ kode_jabatan, tingkat: Number(t) }));
                setData(await api.put<Data>("/api/pengaturan/jenjang", body));
                setPesan({ jenis: "berhasil", teks: "Jenjang penyetuju tersimpan." });
              } catch (e) {
                setPesan({ jenis: "galat", teks: pesanGalat(e) });
              } finally {
                setProses(false);
              }
            }}
          >
            Simpan
          </Tombol>
        </div>
      </Kartu>
    </>
  );
}
