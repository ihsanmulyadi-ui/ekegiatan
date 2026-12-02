"use client";

import { Download, FileText, Paperclip, Trash2, Upload } from "lucide-react";
import { useRef, useState } from "react";
import { api, pesanGalat } from "@/lib/api";
import { urlApi } from "@/lib/base-path";
import { ukuranBerkas, waktuWib } from "@/lib/format";
import type { Berkas } from "@/lib/types";
import { Pesan, Tombol } from "./ui";

export function DaftarBerkas({
  kegiatanId,
  jenis,
  berkas,
  bolehUnggah,
  bolehHapus,
  label,
  berubah,
  tunggal,
}: {
  kegiatanId: string;
  jenis: Berkas["jenis"];
  berkas: Berkas[];
  bolehUnggah: boolean;
  bolehHapus: boolean;
  label: string;
  berubah: () => void;
  tunggal?: boolean;
}) {
  const ref = useRef<HTMLInputElement>(null);
  const [proses, setProses] = useState(false);
  const [galat, setGalat] = useState<string | null>(null);
  const milik = berkas.filter((b) => b.jenis === jenis);

  const unggah = async (f: File) => {
    setGalat(null);
    if (f.size > 10 * 1024 * 1024) {
      setGalat("Ukuran berkas maksimal 10 MB.");
      return;
    }
    const form = new FormData();
    form.append("jenis", jenis);
    form.append("berkas", f);
    setProses(true);
    try {
      await api.unggah(`/api/kegiatan/${kegiatanId}/berkas`, form);
      berubah();
    } catch (e) {
      setGalat(pesanGalat(e));
    } finally {
      setProses(false);
      if (ref.current) ref.current.value = "";
    }
  };

  const hapus = async (b: Berkas) => {
    if (!window.confirm(`Hapus berkas "${b.nama_asli}"?`)) return;
    try {
      await api.hapus(`/api/kegiatan/${kegiatanId}/berkas/${b.id}`);
      berubah();
    } catch (e) {
      setGalat(pesanGalat(e));
    }
  };

  return (
    <div>
      <div className="mb-2 flex items-center justify-between gap-2">
        <h3 className="flex items-center gap-1.5 text-xs font-semibold tracking-wide text-slate-500 uppercase">
          <Paperclip className="size-3.5" aria-hidden /> {label}
        </h3>
        {bolehUnggah && (
          <>
            <input
              ref={ref}
              type="file"
              accept="application/pdf,image/jpeg,image/png"
              className="sr-only"
              aria-label={`Unggah ${label}`}
              onChange={(e) => e.target.files?.[0] && void unggah(e.target.files[0])}
            />
            <Tombol type="button" varian="kedua" ukuran="kecil" memuat={proses} onClick={() => ref.current?.click()}>
              <Upload className="size-3.5" aria-hidden /> {tunggal && milik.length ? "Ganti" : "Unggah"}
            </Tombol>
          </>
        )}
      </div>
      {galat && <div className="mb-2"><Pesan>{galat}</Pesan></div>}
      {milik.length === 0 ? (
        <p className="text-xs text-slate-400">Belum ada berkas.</p>
      ) : (
        <ul className="space-y-1.5">
          {milik.map((b) => (
            <li key={b.id} className="flex items-center gap-2 rounded-lg border border-slate-200 px-2.5 py-2 text-sm">
              <FileText className="size-4 shrink-0 text-slate-400" aria-hidden />
              <span className="min-w-0 flex-1">
                <span className="block truncate">{b.nama_asli}</span>
                <span className="block text-[11px] text-slate-500">{ukuranBerkas(b.ukuran)} · {waktuWib(b.diunggah)}</span>
              </span>
              <a href={urlApi(`/api/kegiatan/${kegiatanId}/berkas/${b.id}`)} className="rounded p-1.5 text-slate-600 hover:bg-slate-100" aria-label={`Unduh ${b.nama_asli}`}>
                <Download className="size-4" />
              </a>
              {bolehHapus && (
                <button type="button" onClick={() => void hapus(b)} className="rounded p-1.5 text-red-600 hover:bg-red-50" aria-label={`Hapus ${b.nama_asli}`}>
                  <Trash2 className="size-4" />
                </button>
              )}
            </li>
          ))}
        </ul>
      )}
      <p className="mt-1.5 text-[11px] text-slate-400">PDF, JPG, atau PNG · maks 10 MB</p>
    </div>
  );
}
