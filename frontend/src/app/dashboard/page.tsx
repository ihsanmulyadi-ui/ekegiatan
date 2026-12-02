"use client";

import { AlertTriangle, ClipboardCheck, FilePenLine, FilePlus, Gauge } from "lucide-react";
import Link from "next/link";
import { BarisKegiatan } from "@/components/kegiatan-umum";
import { Judul, Kartu, Kosong, Memuat, Pesan } from "@/components/ui";
import { useAuth } from "@/lib/auth-context";
import { LABEL_FASE, LABEL_STATUS } from "@/lib/format";
import { useData } from "@/lib/gunakan-data";
import type { Halaman, KegiatanRingkas, Status } from "@/lib/types";

interface Ringkasan {
  cakupan: "semua" | "terlibat";
  per_status: Partial<Record<Status, number>>;
  per_fase: Record<"akan_berlangsung" | "berlangsung" | "perlu_laporan", number>;
  menunggu_saya: number;
  perlu_laporan_saya: number;
  revisi_saya: number;
  beban_saya: { aktif: number; batas: number } | null;
}

function Angka({ label, nilai, ikon: Ikon, href, nada }: { label: string; nilai: React.ReactNode; ikon: typeof Gauge; href?: string; nada: string }) {
  const isi = (
    <div className="flex items-center gap-3 rounded-xl border border-slate-200 bg-white p-4 shadow-sm transition hover:shadow">
      <span className={`grid size-10 shrink-0 place-items-center rounded-lg ${nada}`}><Ikon className="size-5" aria-hidden /></span>
      <span>
        <span className="block text-2xl font-semibold text-slate-900">{nilai}</span>
        <span className="block text-xs text-slate-500">{label}</span>
      </span>
    </div>
  );
  return href ? <Link href={href}>{isi}</Link> : isi;
}

export default function Dasbor() {
  const { profil, punya } = useAuth();
  const r = useData<Ringkasan>("/api/dasbor/ringkasan");
  const menunggu = useData<Halaman<KegiatanRingkas>>("/api/kegiatan?cakupan=perlu_persetujuan&per_halaman=5");
  const terbaru = useData<Halaman<KegiatanRingkas>>("/api/kegiatan?cakupan=terlibat&per_halaman=6");

  return (
    <>
      <Judul
        sub={`Selamat datang, ${profil?.nama ?? ""}`}
        aksi={
          punya("kegiatan:ajukan") && (
            <Link href="/dashboard/kegiatan/baru" className="inline-flex items-center gap-1.5 rounded-lg bg-utama-600 px-3.5 py-2 text-sm font-medium text-white hover:bg-utama-700">
              <FilePlus className="size-4" aria-hidden /> Ajukan kegiatan
            </Link>
          )
        }
      >
        Dasbor
      </Judul>
      {r.galat && <Pesan>{r.galat}</Pesan>}
      {r.data && (
        <div className="mb-6 grid grid-cols-1 gap-3 sm:grid-cols-2 lg:grid-cols-4">
          <Angka label="Menunggu persetujuan saya" nilai={r.data.menunggu_saya} ikon={ClipboardCheck} nada="bg-sky-50 text-sky-700" href="/dashboard/kegiatan?cakupan=perlu_persetujuan" />
          <Angka label="Perlu revisi dari saya" nilai={r.data.revisi_saya} ikon={AlertTriangle} nada="bg-amber-50 text-amber-700" href="/dashboard/kegiatan?cakupan=saya" />
          <Angka label="Laporan yang perlu saya isi" nilai={r.data.perlu_laporan_saya} ikon={FilePenLine} nada="bg-violet-50 text-violet-700" href="/dashboard/kegiatan?cakupan=saya&fase=perlu_laporan" />
          <Angka
            label="Kegiatan aktif saya sebagai panitia"
            nilai={r.data.beban_saya ? `${r.data.beban_saya.aktif}/${r.data.beban_saya.batas}` : "—"}
            ikon={Gauge}
            nada="bg-utama-50 text-utama-700"
          />
        </div>
      )}
      <div className="grid gap-5 lg:grid-cols-3">
        <div className="space-y-5 lg:col-span-2">
          {punya("kegiatan:setujui") && (
            <Kartu judul="Menunggu persetujuan saya" aksi={<Link href="/dashboard/kegiatan?cakupan=perlu_persetujuan" className="text-xs font-medium text-utama-700 hover:underline">Lihat semua</Link>}>
              {menunggu.memuat ? <Memuat /> : menunggu.data?.data.length ? (
                <ul className="space-y-2">{menunggu.data.data.map((k) => <BarisKegiatan key={k.id} k={k} />)}</ul>
              ) : <Kosong>Tidak ada yang menunggu persetujuan Anda.</Kosong>}
            </Kartu>
          )}
          <Kartu judul="Kegiatan saya" aksi={<Link href="/dashboard/kegiatan" className="text-xs font-medium text-utama-700 hover:underline">Lihat semua</Link>}>
            {terbaru.memuat ? <Memuat /> : terbaru.data?.data.length ? (
              <ul className="space-y-2">{terbaru.data.data.map((k) => <BarisKegiatan key={k.id} k={k} />)}</ul>
            ) : <Kosong>Belum ada kegiatan yang melibatkan Anda.</Kosong>}
          </Kartu>
        </div>
        {r.data && (
          <Kartu judul={r.data.cakupan === "semua" ? "Rekap seluruh kegiatan" : "Rekap kegiatan saya"}>
            <dl className="space-y-1.5 text-sm">
              {(Object.keys(LABEL_FASE) as (keyof typeof LABEL_FASE)[]).map((f) => (
                <div key={f} className="flex justify-between gap-2">
                  <dt className="text-slate-600">{LABEL_FASE[f]}</dt>
                  <dd className="font-medium">{r.data!.per_fase[f]}</dd>
                </div>
              ))}
              <div className="my-2 border-t border-slate-100" />
              {(Object.keys(LABEL_STATUS) as Status[])
                .filter((s) => s !== "disetujui")
                .map((s) => (
                  <div key={s} className="flex justify-between gap-2">
                    <dt className="text-slate-600">{LABEL_STATUS[s]}</dt>
                    <dd className="font-medium">{r.data!.per_status[s] ?? 0}</dd>
                  </div>
                ))}
            </dl>
          </Kartu>
        )}
      </div>
    </>
  );
}
