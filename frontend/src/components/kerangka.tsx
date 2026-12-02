"use client";

import clsx from "clsx";
import {
  ArrowLeft,
  Bell,
  CalendarCheck,
  ChevronDown,
  FilePlus,
  Gauge,
  LayoutDashboard,
  ListOrdered,
  LogOut,
  Menu as IkonMenu,
  Network,
  Settings,
  Users,
  X,
  type LucideIcon,
} from "lucide-react";
import Link from "next/link";
import { usePathname, useRouter } from "next/navigation";
import { useEffect, useRef, useState, type ReactNode } from "react";
import { keluar } from "@/lib/api";
import { useAuth } from "@/lib/auth-context";
import { PORTAL_URL } from "@/lib/base-path";
import { waktuWib } from "@/lib/format";
import { useMenus, type Menu } from "@/lib/menus-context";
import { useNotifikasi } from "@/lib/notifications-context";
import { Memuat, Pesan } from "./ui";

const IKON: Record<string, LucideIcon> = {
  LayoutDashboard,
  CalendarCheck,
  FilePlus,
  Users,
  Settings,
  ListOrdered,
  Network,
  Gauge,
};

function aktif(path: string | null, sekarang: string): boolean {
  if (!path) return false;
  if (path === "/dashboard") return sekarang === "/dashboard";
  if (path === "/dashboard/kegiatan") {
    return sekarang === path || (sekarang.startsWith(`${path}/`) && !sekarang.startsWith(`${path}/baru`));
  }
  return sekarang === path || sekarang.startsWith(`${path}/`);
}

function ItemMenu({ m, sekarang, tutup }: { m: Menu; sekarang: string; tutup: () => void }) {
  const Ikon = (m.icon && IKON[m.icon]) || CalendarCheck;
  const [buka, setBuka] = useState(() => m.children.some((c) => aktif(c.path, sekarang)));
  if (m.children.length > 0) {
    return (
      <li>
        <button
          type="button"
          onClick={() => setBuka((b) => !b)}
          aria-expanded={buka}
          className="flex w-full items-center gap-3 rounded-lg px-3 py-2 text-sm font-medium text-slate-600 hover:bg-slate-100"
        >
          <Ikon className="size-4.5" aria-hidden />
          <span className="flex-1 text-left">{m.label}</span>
          <ChevronDown className={clsx("size-4 transition-transform", buka && "rotate-180")} aria-hidden />
        </button>
        {buka && (
          <ul className="mt-1 space-y-0.5 pl-4">
            {m.children.map((c) => (
              <ItemMenu key={c.id} m={c} sekarang={sekarang} tutup={tutup} />
            ))}
          </ul>
        )}
      </li>
    );
  }
  const on = aktif(m.path, sekarang);
  return (
    <li>
      <Link
        href={m.path ?? "/dashboard"}
        onClick={tutup}
        aria-current={on ? "page" : undefined}
        className={clsx(
          "flex items-center gap-3 rounded-lg px-3 py-2 text-sm font-medium",
          on ? "bg-utama-50 text-utama-700" : "text-slate-600 hover:bg-slate-100",
        )}
      >
        <Ikon className="size-4.5" aria-hidden />
        {m.label}
      </Link>
    </li>
  );
}

function Lonceng() {
  const { daftar, belum, baca, bacaSemua } = useNotifikasi();
  const [buka, setBuka] = useState(false);
  const ref = useRef<HTMLDivElement>(null);
  const router = useRouter();
  useEffect(() => {
    const klik = (e: MouseEvent) => {
      if (ref.current && !ref.current.contains(e.target as Node)) setBuka(false);
    };
    const esc = (e: KeyboardEvent) => e.key === "Escape" && setBuka(false);
    document.addEventListener("mousedown", klik);
    document.addEventListener("keydown", esc);
    return () => {
      document.removeEventListener("mousedown", klik);
      document.removeEventListener("keydown", esc);
    };
  }, []);
  return (
    <div className="relative" ref={ref}>
      <button
        type="button"
        onClick={() => setBuka((b) => !b)}
        aria-expanded={buka}
        aria-label={`Notifikasi${belum ? `, ${belum} belum dibaca` : ""}`}
        className="relative rounded-full p-2 text-slate-600 hover:bg-slate-100"
      >
        <Bell className="size-5" />
        {belum > 0 && (
          <span className="absolute -top-0.5 -right-0.5 min-w-4.5 rounded-full bg-red-600 px-1 text-center text-[10px] leading-4.5 font-semibold text-white">
            {belum > 99 ? "99+" : belum}
          </span>
        )}
      </button>
      {buka && (
        <div className="fixed inset-x-3 top-14 z-30 overflow-hidden rounded-xl border border-slate-200 bg-white shadow-lg sm:absolute sm:inset-x-auto sm:top-auto sm:right-0 sm:mt-2 sm:w-[22rem]">
          <div className="flex items-center justify-between border-b border-slate-100 px-3 py-2">
            <span className="text-sm font-semibold">Notifikasi</span>
            {belum > 0 && (
              <button type="button" onClick={() => void bacaSemua()} className="text-xs font-medium text-utama-700 hover:underline">
                Tandai semua dibaca
              </button>
            )}
          </div>
          <ul className="max-h-96 overflow-y-auto">
            {daftar.length === 0 && <li className="px-3 py-6 text-center text-sm text-slate-500">Belum ada notifikasi.</li>}
            {daftar.map((n) => (
              <li key={n.id}>
                <button
                  type="button"
                  onClick={async () => {
                    setBuka(false);
                    if (!n.is_read) await baca(n.id);
                    if (n.link) router.push(n.link);
                  }}
                  className={clsx("block w-full border-b border-slate-50 px-3 py-2.5 text-left hover:bg-slate-50", !n.is_read && "bg-utama-50/40")}
                >
                  <span className="flex items-start gap-2">
                    {!n.is_read && <span className="mt-1.5 size-2 shrink-0 rounded-full bg-utama-500" aria-label="Belum dibaca" />}
                    <span className="min-w-0">
                      <span className="block text-sm font-medium text-slate-800">{n.title}</span>
                      {n.body && <span className="mt-0.5 line-clamp-2 block text-xs text-slate-500">{n.body}</span>}
                      <span className="mt-1 block text-[11px] text-slate-400">{waktuWib(n.created_at)}</span>
                    </span>
                  </span>
                </button>
              </li>
            ))}
          </ul>
        </div>
      )}
    </div>
  );
}

export function Kerangka({ children }: { children: ReactNode }) {
  const { profil, memuat, galat, punya } = useAuth();
  const { menus } = useMenus();
  const sekarang = usePathname() ?? "/dashboard";
  const [laci, setLaci] = useState(false);
  const tutup = () => setLaci(false);

  const sidebar = (
    <nav aria-label="Menu eKegiatan" className="flex h-full flex-col">
      <div className="flex items-center gap-2 px-4 py-4">
        <span className="grid size-8 place-items-center rounded-lg bg-utama-600 text-white">
          <CalendarCheck className="size-4.5" aria-hidden />
        </span>
        <span>
          <span className="block text-sm font-semibold text-slate-900">eKegiatan</span>
          <span className="block text-[11px] text-slate-500">FK Unisba</span>
        </span>
      </div>
      <ul className="flex-1 space-y-0.5 overflow-y-auto px-3">
        {menus.map((m) => (
          <ItemMenu key={m.id} m={m} sekarang={sekarang} tutup={tutup} />
        ))}
      </ul>
      <div className="border-t border-slate-100 p-3">
        <a href={`${PORTAL_URL}/`} className="flex items-center gap-2 rounded-lg px-3 py-2 text-sm text-slate-600 hover:bg-slate-100">
          <ArrowLeft className="size-4" aria-hidden /> Kembali ke Portal
        </a>
      </div>
    </nav>
  );

  return (
    <div className="min-h-screen">
      <a href="#isi" className="sr-only focus:not-sr-only focus:absolute focus:top-2 focus:left-2 focus:z-50 focus:rounded focus:bg-white focus:px-3 focus:py-2">
        Lompat ke isi
      </a>
      <aside className="fixed inset-y-0 left-0 z-20 hidden w-64 border-r border-slate-200 bg-white lg:block">{sidebar}</aside>
      {laci && (
        <div className="fixed inset-0 z-40 lg:hidden" role="dialog" aria-modal="true" aria-label="Menu">
          <div className="absolute inset-0 bg-slate-900/40" onClick={tutup} />
          <aside className="absolute inset-y-0 left-0 w-72 max-w-[85vw] bg-white shadow-xl">
            <button type="button" onClick={tutup} className="absolute top-3 right-3 rounded p-1.5 text-slate-500 hover:bg-slate-100" aria-label="Tutup menu">
              <X className="size-5" />
            </button>
            {sidebar}
          </aside>
        </div>
      )}
      <div className="lg:pl-64">
        <header className="sticky top-0 z-10 flex h-14 items-center gap-2 border-b border-slate-200 bg-white/90 px-3 backdrop-blur sm:px-6">
          <button type="button" onClick={() => setLaci(true)} className="rounded p-2 text-slate-600 hover:bg-slate-100 lg:hidden" aria-label="Buka menu">
            <IkonMenu className="size-5" />
          </button>
          <div className="flex-1" />
          {profil && <Lonceng />}
          {profil && (
            <div className="flex items-center gap-2 pl-1">
              <div className="hidden text-right sm:block">
                <div className="max-w-56 truncate text-sm font-medium text-slate-800">{profil.nama}</div>
                <div className="max-w-56 truncate text-[11px] text-slate-500">
                  {profil.jabatan[0]?.nama ?? profil.nik ?? profil.username}
                </div>
              </div>
              <button type="button" onClick={() => void keluar()} className="rounded-full p-2 text-slate-600 hover:bg-slate-100" aria-label="Keluar" title="Keluar">
                <LogOut className="size-5" />
              </button>
            </div>
          )}
        </header>
        {profil?.menyamar && (
          <div className="bg-amber-100 px-4 py-1.5 text-center text-xs text-amber-900">Sesi menyamar: Anda sedang masuk sebagai {profil.nama}.</div>
        )}
        <main id="isi" className="mx-auto max-w-6xl px-3 py-5 sm:px-6 sm:py-6">
          {memuat ? (
            <Memuat />
          ) : galat ? (
            <Pesan>{galat}</Pesan>
          ) : !punya("kegiatan:buka") ? (
            <Pesan jenis="peringatan">Akun Anda belum memiliki akses ke eKegiatan. Hubungi admin fakultas.</Pesan>
          ) : (
            children
          )}
        </main>
      </div>
    </div>
  );
}
