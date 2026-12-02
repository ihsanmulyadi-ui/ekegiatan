"use client";

import { Search } from "lucide-react";
import Link from "next/link";
import { useEffect, useState } from "react";
import { Isian, Judul, Kartu, Kosong, Memuat, Pesan, Tombol } from "@/components/ui";
import { useAuth } from "@/lib/auth-context";
import { LABEL_STATUS } from "@/lib/format";
import { useData } from "@/lib/gunakan-data";
import type { Status } from "@/lib/types";

interface Baris {
  user_id: string;
  nama: string;
  nik: string | null;
  aktif: number;
  batas: number;
  kegiatan: { id: string; nama: string; status: Status }[];
}

export default function Beban() {
  const { punya } = useAuth();
  const [q, setQ] = useState("");
  const [cari, setCari] = useState("");
  const [hanyaAktif, setHanyaAktif] = useState(true);
  const [hal, setHal] = useState(1);
  useEffect(() => {
    const t = setTimeout(() => {
      setCari(q);
      setHal(1);
    }, 350);
    return () => clearTimeout(t);
  }, [q]);
  const { data, galat, memuat } = useData<{ data: Baris[]; total: number; per_halaman: number; batas_bawaan: number }>(
    punya("kegiatan:pantau") ? `/api/beban?per_halaman=25&halaman=${hal}&hanya_aktif=${hanyaAktif}&q=${encodeURIComponent(cari)}` : null,
  );
  if (!punya("kegiatan:pantau")) return <Pesan>Anda tidak memiliki izin melihat beban panitia.</Pesan>;
  const jumlahHal = data ? Math.max(1, Math.ceil(data.total / data.per_halaman)) : 1;
  return (
    <>
      <Judul sub={data ? `Batas bawaan ${data.batas_bawaan} kegiatan aktif per pegawai` : undefined}>Beban panitia</Judul>
      <Kartu>
        <div className="mb-3 flex flex-wrap items-center gap-3">
          <div className="relative min-w-60 flex-1">
            <Search className="pointer-events-none absolute top-2.5 left-3 size-4 text-slate-400" aria-hidden />
            <Isian aria-label="Cari pegawai" placeholder="Cari nama atau NIK…" value={q} onChange={(e) => setQ(e.target.value)} className="pl-9" />
          </div>
          <label className="flex items-center gap-2 text-sm text-slate-600">
            <input type="checkbox" checked={hanyaAktif} onChange={(e) => { setHanyaAktif(e.target.checked); setHal(1); }} />
            Hanya yang sedang menjadi panitia
          </label>
        </div>
        {galat && <Pesan>{galat}</Pesan>}
        {memuat && !data ? <Memuat /> : data && data.data.length === 0 ? <Kosong>Tidak ada data.</Kosong> : (
          <div className="overflow-x-auto">
            <table className="w-full min-w-[36rem] text-sm">
              <thead>
                <tr className="border-b border-slate-200 text-left text-xs text-slate-500">
                  <th className="py-2 pr-3 font-medium">Pegawai</th>
                  <th className="w-40 py-2 pr-3 font-medium">Beban</th>
                  <th className="py-2 font-medium">Kegiatan aktif</th>
                </tr>
              </thead>
              <tbody>
                {data?.data.map((b) => {
                  const persen = b.batas > 0 ? Math.min(100, Math.round((b.aktif / b.batas) * 100)) : 100;
                  const nada = b.aktif >= b.batas ? "bg-red-500" : persen >= 70 ? "bg-amber-500" : "bg-utama-500";
                  return (
                    <tr key={b.user_id} className="border-b border-slate-100 align-top">
                      <td className="py-2.5 pr-3"><span className="block font-medium">{b.nama}</span><span className="text-xs text-slate-500">{b.nik}</span></td>
                      <td className="py-2.5 pr-3">
                        <span className="text-sm font-medium">{b.aktif}/{b.batas}</span>
                        <span className="mt-1 block h-1.5 w-full overflow-hidden rounded-full bg-slate-100" role="img" aria-label={`${b.aktif} dari ${b.batas}`}>
                          <span className={`block h-full ${nada}`} style={{ width: `${persen}%` }} />
                        </span>
                      </td>
                      <td className="py-2.5">
                        <ul className="space-y-0.5">
                          {b.kegiatan.map((k) => (
                            <li key={k.id}><Link href={`/dashboard/kegiatan/${k.id}`} className="text-utama-700 hover:underline">{k.nama}</Link> <span className="text-xs text-slate-500">· {LABEL_STATUS[k.status]}</span></li>
                          ))}
                          {b.kegiatan.length === 0 && <li className="text-xs text-slate-400">—</li>}
                        </ul>
                      </td>
                    </tr>
                  );
                })}
              </tbody>
            </table>
          </div>
        )}
        {jumlahHal > 1 && (
          <div className="mt-3 flex items-center justify-center gap-2">
            <Tombol varian="kedua" ukuran="kecil" disabled={hal <= 1} onClick={() => setHal(hal - 1)}>Sebelumnya</Tombol>
            <span className="text-sm text-slate-600">Halaman {hal} dari {jumlahHal}</span>
            <Tombol varian="kedua" ukuran="kecil" disabled={hal >= jumlahHal} onClick={() => setHal(hal + 1)}>Berikutnya</Tombol>
          </div>
        )}
      </Kartu>
    </>
  );
}
