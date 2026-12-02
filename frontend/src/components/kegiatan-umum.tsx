"use client";

import { CalendarDays, MapPin, User } from "lucide-react";
import Link from "next/link";
import { labelStatus, namaTingkat, nadaStatus, rentangTanggal } from "@/lib/format";
import type { Fase, KegiatanRingkas, Status } from "@/lib/types";
import { Lencana } from "./ui";

export function LencanaStatus({ status, fase }: { status: Status; fase: Fase | null }) {
  return <Lencana nada={nadaStatus(status, fase)}>{labelStatus(status, fase)}</Lencana>;
}

export function BarisKegiatan({ k }: { k: KegiatanRingkas }) {
  return (
    <li>
      <Link
        href={`/dashboard/kegiatan/${k.id}`}
        className="block rounded-lg border border-slate-200 bg-white px-4 py-3 transition hover:border-utama-500/50 hover:shadow-sm"
      >
        <div className="flex flex-wrap items-start justify-between gap-2">
          <span className="min-w-0 flex-1 font-medium text-slate-900">{k.nama}</span>
          <LencanaStatus status={k.status} fase={k.fase} />
        </div>
        <div className="mt-1.5 flex flex-wrap gap-x-4 gap-y-1 text-xs text-slate-500">
          <span className="inline-flex items-center gap-1"><CalendarDays className="size-3.5" aria-hidden />{rentangTanggal(k.mulai, k.selesai)}</span>
          <span className="inline-flex items-center gap-1"><MapPin className="size-3.5" aria-hidden />{k.tempat}</span>
          {k.ketua && <span className="inline-flex items-center gap-1"><User className="size-3.5" aria-hidden />Ketua: {k.ketua.nama}</span>}
        </div>
        {k.menunggu && (
          <div className="mt-1.5 text-xs text-sky-700">
            Menunggu {namaTingkat(k.menunggu.tingkat)}
            {k.menunggu.penyetuju ? ` — ${k.menunggu.penyetuju.nama}` : ""} ({k.menunggu.tahap === "tor" ? "TOR" : "laporan"})
          </div>
        )}
      </Link>
    </li>
  );
}
