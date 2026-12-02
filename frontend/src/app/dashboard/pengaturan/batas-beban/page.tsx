"use client";

import { Plus, Trash2, UserRound } from "lucide-react";
import { useEffect, useState } from "react";
import { Isian, Judul, Kartu, Kolom, Memuat, Pesan, Tombol } from "@/components/ui";
import { api, pesanGalat } from "@/lib/api";
import { useAuth } from "@/lib/auth-context";
import { useData } from "@/lib/gunakan-data";
import type { PegawaiRef } from "@/lib/types";

interface Data {
  bawaan: number;
  pengecualian: { user_id: string; batas: number; nama: string | null; nik: string | null }[];
}

export default function BatasBeban() {
  const { punya } = useAuth();
  const { data, memuat, setData } = useData<Data>(punya("kegiatan:kelola") ? "/api/pengaturan/batas-beban" : null);
  if (!punya("kegiatan:kelola")) return <Pesan>Anda tidak memiliki izin mengelola pengaturan.</Pesan>;
  if (memuat || !data) return <Memuat />;
  return <FormBatas data={data} setData={setData} />;
}

function FormBatas({ data, setData }: { data: Data; setData: (d: Data) => void }) {
  const [bawaan, setBawaan] = useState(data.bawaan);
  const [daftar, setDaftar] = useState<Data["pengecualian"]>(data.pengecualian);
  const [q, setQ] = useState("");
  const [hasil, setHasil] = useState<PegawaiRef[]>([]);
  const [pesan, setPesan] = useState<{ jenis: "galat" | "berhasil"; teks: string } | null>(null);
  const [proses, setProses] = useState(false);

  useEffect(() => {
    if (!q.trim()) {
      const t = setTimeout(() => setHasil([]), 0);
      return () => clearTimeout(t);
    }
    const t = setTimeout(() => {
      api.get<PegawaiRef[]>(`/api/referensi/pegawai?per_halaman=8&q=${encodeURIComponent(q)}`).then(setHasil).catch(() => setHasil([]));
    }, 300);
    return () => clearTimeout(t);
  }, [q]);

  return (
    <>
      <Judul sub="Jumlah maksimal kegiatan aktif yang boleh diikuti seorang pegawai sebagai panitia.">Batas beban panitia</Judul>
      <div className="space-y-5">
        {pesan && <Pesan jenis={pesan.jenis}>{pesan.teks}</Pesan>}
        <Kartu judul="Batas bawaan">
          <div className="max-w-48">
            <Kolom label="Kegiatan aktif per pegawai" bantuan="Berlaku untuk semua pegawai tanpa pengecualian.">
              {(id, d) => <Isian id={id} aria-describedby={d} type="number" min={1} max={100} value={bawaan} onChange={(e) => setBawaan(Number(e.target.value))} />}
            </Kolom>
          </div>
        </Kartu>
        <Kartu judul="Pengecualian per pegawai">
          <div className="relative mb-3">
            <Isian aria-label="Cari pegawai untuk ditambahkan" placeholder="Cari pegawai untuk ditambahkan…" value={q} onChange={(e) => setQ(e.target.value)} />
            {hasil.length > 0 && (
              <ul className="absolute z-10 mt-1 w-full rounded-lg border border-slate-200 bg-white py-1 shadow-lg">
                {hasil.map((p) => (
                  <li key={p.id}>
                    <button type="button" className="flex w-full items-center justify-between px-3 py-2 text-left text-sm hover:bg-slate-50" onClick={() => {
                      if (!daftar.some((x) => x.user_id === p.id)) setDaftar([...daftar, { user_id: p.id, batas: bawaan, nama: p.nama, nik: p.nik }]);
                      setQ("");
                    }}>
                      <span>{p.nama} <span className="text-xs text-slate-500">{p.nik}</span></span>
                      <Plus className="size-4 text-slate-400" aria-hidden />
                    </button>
                  </li>
                ))}
              </ul>
            )}
          </div>
          {daftar.length === 0 ? <p className="text-sm text-slate-400">Belum ada pengecualian.</p> : (
            <ul className="space-y-2">
              {daftar.map((x) => (
                <li key={x.user_id} className="flex items-center gap-2 rounded-lg border border-slate-200 px-3 py-2">
                  <UserRound className="size-4 text-slate-400" aria-hidden />
                  <span className="min-w-0 flex-1 text-sm"><span className="block truncate">{x.nama ?? x.user_id}</span><span className="text-xs text-slate-500">{x.nik}</span></span>
                  <Isian aria-label={`Batas untuk ${x.nama}`} type="number" min={0} max={100} className="w-20" value={x.batas} onChange={(e) => setDaftar(daftar.map((y) => (y.user_id === x.user_id ? { ...y, batas: Number(e.target.value) } : y)))} />
                  <Tombol varian="hantu" aria-label={`Hapus pengecualian ${x.nama}`} onClick={() => setDaftar(daftar.filter((y) => y.user_id !== x.user_id))}><Trash2 className="size-4" /></Tombol>
                </li>
              ))}
            </ul>
          )}
        </Kartu>
        <div className="flex justify-end">
          <Tombol memuat={proses} onClick={async () => {
            setProses(true);
            setPesan(null);
            try {
              setData(await api.put<Data>("/api/pengaturan/batas-beban", { bawaan, pengecualian: daftar.map((x) => ({ user_id: x.user_id, batas: x.batas })) }));
              setPesan({ jenis: "berhasil", teks: "Batas beban tersimpan." });
            } catch (e) {
              setPesan({ jenis: "galat", teks: pesanGalat(e) });
            } finally {
              setProses(false);
            }
          }}>Simpan</Tombol>
        </div>
      </div>
    </>
  );
}
