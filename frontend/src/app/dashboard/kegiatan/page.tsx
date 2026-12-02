"use client";

import { ChevronLeft, ChevronRight, FilePlus, Search } from "lucide-react";
import Link from "next/link";
import { usePathname, useRouter, useSearchParams } from "next/navigation";
import { Suspense, useEffect, useState } from "react";
import { BarisKegiatan } from "@/components/kegiatan-umum";
import { Isian, Judul, Kosong, Memuat, Pesan, Pilihan, Tombol } from "@/components/ui";
import { useAuth } from "@/lib/auth-context";
import { LABEL_STATUS } from "@/lib/format";
import { useData } from "@/lib/gunakan-data";
import type { Halaman, KegiatanRingkas, Status } from "@/lib/types";

const CAKUPAN = [
  { k: "terlibat", label: "Terkait saya" },
  { k: "perlu_persetujuan", label: "Perlu persetujuan saya", izin: "kegiatan:setujui" },
  { k: "saya", label: "Saya panitia/pengaju" },
  { k: "semua", label: "Semua kegiatan", izin: "kegiatan:pantau" },
];

function DaftarKegiatan() {
  const sp = useSearchParams();
  const router = useRouter();
  const pathname = usePathname();
  const { punya } = useAuth();
  const cakupan = sp.get("cakupan") ?? "terlibat";
  const status = sp.get("status") ?? "";
  const fase = sp.get("fase") ?? "";
  const q = sp.get("q") ?? "";
  const hal = Number(sp.get("halaman") ?? "1") || 1;
  const [cari, setCari] = useState(q);

  const ubah = (ganti: Record<string, string>) => {
    const p = new URLSearchParams(sp.toString());
    for (const [k, v] of Object.entries(ganti)) {
      if (v) p.set(k, v);
      else p.delete(k);
    }
    if (!("halaman" in ganti)) p.delete("halaman");
    router.replace(`${pathname}?${p.toString()}`);
  };

  useEffect(() => {
    const t = setTimeout(() => {
      if (cari !== q) ubah({ q: cari });
    }, 400);
    return () => clearTimeout(t);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [cari]);

  const qs = new URLSearchParams({ cakupan, halaman: String(hal), per_halaman: "20" });
  if (status) qs.set("status", status);
  if (fase) qs.set("fase", fase);
  if (q) qs.set("q", q);
  const { data, galat, memuat } = useData<Halaman<KegiatanRingkas>>(`/api/kegiatan?${qs.toString()}`);
  const jumlahHal = data ? Math.max(1, Math.ceil(data.total / data.per_halaman)) : 1;

  return (
    <>
      <Judul
        sub={data ? `${data.total} kegiatan` : undefined}
        aksi={
          punya("kegiatan:ajukan") && (
            <Link href="/dashboard/kegiatan/baru" className="inline-flex items-center gap-1.5 rounded-lg bg-utama-600 px-3.5 py-2 text-sm font-medium text-white hover:bg-utama-700">
              <FilePlus className="size-4" aria-hidden /> Ajukan kegiatan
            </Link>
          )
        }
      >
        Kegiatan
      </Judul>
      <div className="mb-3 flex flex-wrap gap-1.5" role="tablist" aria-label="Cakupan">
        {CAKUPAN.filter((c) => !c.izin || punya(c.izin)).map((c) => (
          <button
            key={c.k}
            type="button"
            role="tab"
            aria-selected={cakupan === c.k}
            onClick={() => ubah({ cakupan: c.k })}
            className={`rounded-full px-3 py-1.5 text-xs font-medium ${cakupan === c.k ? "bg-utama-600 text-white" : "bg-white text-slate-600 ring-1 ring-slate-200 hover:bg-slate-50"}`}
          >
            {c.label}
          </button>
        ))}
      </div>
      <div className="mb-4 grid gap-2 sm:grid-cols-[1fr_14rem_12rem]">
        <div className="relative">
          <Search className="pointer-events-none absolute top-2.5 left-3 size-4 text-slate-400" aria-hidden />
          <Isian aria-label="Cari nama atau tempat kegiatan" placeholder="Cari nama atau tempat…" value={cari} onChange={(e) => setCari(e.target.value)} className="pl-9" />
        </div>
        <Pilihan aria-label="Saring status" value={status} onChange={(e) => ubah({ status: e.target.value, fase: "" })}>
          <option value="">Semua status</option>
          {(Object.keys(LABEL_STATUS) as Status[]).map((s) => <option key={s} value={s}>{LABEL_STATUS[s]}</option>)}
        </Pilihan>
        <Pilihan aria-label="Saring fase" value={fase} onChange={(e) => ubah({ fase: e.target.value, status: "" })}>
          <option value="">Semua fase</option>
          <option value="akan_berlangsung">Akan berlangsung</option>
          <option value="berlangsung">Sedang berlangsung</option>
          <option value="perlu_laporan">Perlu laporan</option>
        </Pilihan>
      </div>
      {galat && <Pesan>{galat}</Pesan>}
      {memuat && !data ? <Memuat /> : data && data.data.length === 0 ? (
        <Kosong>Tidak ada kegiatan yang cocok.</Kosong>
      ) : (
        <ul className="space-y-2">{data?.data.map((k) => <BarisKegiatan key={k.id} k={k} />)}</ul>
      )}
      {data && jumlahHal > 1 && (
        <nav className="mt-4 flex items-center justify-center gap-2" aria-label="Halaman">
          <Tombol varian="kedua" ukuran="kecil" disabled={hal <= 1} onClick={() => ubah({ halaman: String(hal - 1) })}>
            <ChevronLeft className="size-4" aria-hidden /> Sebelumnya
          </Tombol>
          <span className="text-sm text-slate-600">Halaman {hal} dari {jumlahHal}</span>
          <Tombol varian="kedua" ukuran="kecil" disabled={hal >= jumlahHal} onClick={() => ubah({ halaman: String(hal + 1) })}>
            Berikutnya <ChevronRight className="size-4" aria-hidden />
          </Tombol>
        </nav>
      )}
    </>
  );
}

export default function HalamanDaftar() {
  return (
    <Suspense fallback={<Memuat />}>
      <DaftarKegiatan />
    </Suspense>
  );
}
