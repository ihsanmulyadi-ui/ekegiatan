"use client";

import { Plus, Save, Trash2 } from "lucide-react";
import { useState } from "react";
import { Isian, Judul, Kartu, Lencana, Memuat, Pesan, Tombol } from "@/components/ui";
import { api, pesanGalat } from "@/lib/api";
import { useAuth } from "@/lib/auth-context";
import { useData } from "@/lib/gunakan-data";

interface PosisiKelola {
  id: string;
  nama: string;
  urutan: number;
  aktif: boolean;
  sistem: boolean;
  dipakai: number;
}

function Baris({ p, berubah, setPesan }: { p: PosisiKelola; berubah: () => void; setPesan: (s: string | null) => void }) {
  const [nama, setNama] = useState(p.nama);
  const [urutan, setUrutan] = useState(p.urutan);
  const [aktif, setAktif] = useState(p.aktif);
  const berbeda = nama !== p.nama || urutan !== p.urutan || aktif !== p.aktif;
  return (
    <tr className="border-b border-slate-100">
      <td className="py-2 pr-2"><Isian aria-label="Nama posisi" value={nama} disabled={p.sistem} onChange={(e) => setNama(e.target.value)} /></td>
      <td className="w-24 py-2 pr-2"><Isian aria-label="Urutan" type="number" value={urutan} disabled={p.sistem} onChange={(e) => setUrutan(Number(e.target.value))} /></td>
      <td className="py-2 pr-2 text-center"><input type="checkbox" aria-label="Aktif" checked={aktif} disabled={p.sistem} onChange={(e) => setAktif(e.target.checked)} /></td>
      <td className="py-2 pr-2 text-xs text-slate-500">{p.sistem ? <Lencana nada="hijau">Sistem</Lencana> : `${p.dipakai}×`}</td>
      <td className="py-2 text-right whitespace-nowrap">
        {!p.sistem && (
          <>
            <Tombol varian="hantu" ukuran="kecil" disabled={!berbeda} aria-label="Simpan" onClick={async () => {
              try { await api.put(`/api/pengaturan/posisi/${p.id}`, { nama, urutan, aktif }); setPesan(null); berubah(); } catch (e) { setPesan(pesanGalat(e)); }
            }}><Save className="size-4" /></Tombol>
            <Tombol varian="hantu" ukuran="kecil" className="text-red-600" aria-label="Hapus" disabled={p.dipakai > 0} title={p.dipakai > 0 ? "Sudah dipakai; nonaktifkan saja" : undefined} onClick={async () => {
              if (!window.confirm(`Hapus posisi "${p.nama}"?`)) return;
              try { await api.hapus(`/api/pengaturan/posisi/${p.id}`); setPesan(null); berubah(); } catch (e) { setPesan(pesanGalat(e)); }
            }}><Trash2 className="size-4" /></Tombol>
          </>
        )}
      </td>
    </tr>
  );
}

export default function PengaturanPosisi() {
  const { punya } = useAuth();
  const { data, memuat, muatUlang } = useData<PosisiKelola[]>(punya("kegiatan:kelola") ? "/api/pengaturan/posisi" : null);
  const [nama, setNama] = useState("");
  const [pesan, setPesan] = useState<string | null>(null);
  if (!punya("kegiatan:kelola")) return <Pesan>Anda tidak memiliki izin mengelola pengaturan.</Pesan>;
  return (
    <>
      <Judul sub="Posisi yang bisa dipilih pada susunan panitia. Posisi Ketua adalah posisi sistem.">Posisi panitia</Judul>
      <Kartu>
        {pesan && <div className="mb-3"><Pesan>{pesan}</Pesan></div>}
        <form
          className="mb-4 flex gap-2"
          onSubmit={async (e) => {
            e.preventDefault();
            try {
              await api.post("/api/pengaturan/posisi", { nama, urutan: (data?.length ?? 0) + 1, aktif: true });
              setNama("");
              setPesan(null);
              muatUlang();
            } catch (err) {
              setPesan(pesanGalat(err));
            }
          }}
        >
          <Isian aria-label="Nama posisi baru" placeholder="Nama posisi baru" value={nama} onChange={(e) => setNama(e.target.value)} />
          <Tombol type="submit" disabled={!nama.trim()}><Plus className="size-4" aria-hidden /> Tambah</Tombol>
        </form>
        {memuat ? <Memuat /> : (
          <div className="overflow-x-auto">
            <table className="w-full min-w-[30rem] text-sm">
              <thead><tr className="border-b border-slate-200 text-left text-xs text-slate-500"><th className="py-2 font-medium">Nama</th><th className="py-2 font-medium">Urutan</th><th className="py-2 text-center font-medium">Aktif</th><th className="py-2 font-medium">Dipakai</th><th /></tr></thead>
              <tbody>{data?.map((p) => <Baris key={`${p.id}-${p.nama}-${p.urutan}-${p.aktif}`} p={p} berubah={muatUlang} setPesan={setPesan} />)}</tbody>
            </table>
          </div>
        )}
      </Kartu>
    </>
  );
}
