"use client";

import clsx from "clsx";
import { Loader2, X } from "lucide-react";
import {
  forwardRef,
  useEffect,
  useId,
  useRef,
  type ButtonHTMLAttributes,
  type InputHTMLAttributes,
  type ReactNode,
  type SelectHTMLAttributes,
  type TextareaHTMLAttributes,
} from "react";
import type { Nada } from "@/lib/format";

type Varian = "utama" | "kedua" | "hantu" | "bahaya" | "peringatan";

export function Tombol({
  varian = "utama",
  ukuran = "sedang",
  memuat,
  className,
  children,
  disabled,
  ...p
}: ButtonHTMLAttributes<HTMLButtonElement> & { varian?: Varian; ukuran?: "kecil" | "sedang"; memuat?: boolean }) {
  return (
    <button
      {...p}
      disabled={disabled || memuat}
      className={clsx(
        "inline-flex items-center justify-center gap-1.5 rounded-lg font-medium transition-colors disabled:cursor-not-allowed disabled:opacity-60",
        ukuran === "kecil" ? "px-2.5 py-1.5 text-xs" : "px-3.5 py-2 text-sm",
        varian === "utama" && "bg-utama-600 text-white hover:bg-utama-700",
        varian === "kedua" && "border border-slate-300 bg-white text-slate-700 hover:bg-slate-50",
        varian === "hantu" && "text-slate-600 hover:bg-slate-100",
        varian === "bahaya" && "bg-red-600 text-white hover:bg-red-700",
        varian === "peringatan" && "bg-amber-500 text-white hover:bg-amber-600",
        className,
      )}
    >
      {memuat && <Loader2 className="size-4 animate-spin" aria-hidden />}
      {children}
    </button>
  );
}

const NADA: Record<Nada, string> = {
  abu: "bg-slate-100 text-slate-700 ring-slate-200",
  biru: "bg-sky-50 text-sky-700 ring-sky-200",
  kuning: "bg-amber-50 text-amber-800 ring-amber-200",
  hijau: "bg-utama-50 text-utama-700 ring-utama-100",
  merah: "bg-red-50 text-red-700 ring-red-200",
  ungu: "bg-violet-50 text-violet-700 ring-violet-200",
};

export function Lencana({ nada = "abu", children }: { nada?: Nada; children: ReactNode }) {
  return (
    <span className={clsx("inline-flex items-center rounded-full px-2 py-0.5 text-xs font-medium ring-1 ring-inset whitespace-nowrap", NADA[nada])}>
      {children}
    </span>
  );
}

export function Kartu({ judul, aksi, children, className }: { judul?: ReactNode; aksi?: ReactNode; children: ReactNode; className?: string }) {
  return (
    <section className={clsx("rounded-xl border border-slate-200 bg-white shadow-sm", className)}>
      {(judul || aksi) && (
        <header className="flex flex-wrap items-center justify-between gap-2 border-b border-slate-100 px-4 py-3">
          {judul && <h2 className="text-sm font-semibold text-slate-800">{judul}</h2>}
          {aksi}
        </header>
      )}
      <div className="p-4">{children}</div>
    </section>
  );
}

export function Pesan({ jenis = "galat", children }: { jenis?: "galat" | "info" | "berhasil" | "peringatan"; children: ReactNode }) {
  return (
    <div
      role={jenis === "galat" ? "alert" : "status"}
      className={clsx(
        "rounded-lg border px-3 py-2 text-sm",
        jenis === "galat" && "border-red-200 bg-red-50 text-red-800",
        jenis === "info" && "border-sky-200 bg-sky-50 text-sky-800",
        jenis === "berhasil" && "border-utama-100 bg-utama-50 text-utama-800",
        jenis === "peringatan" && "border-amber-200 bg-amber-50 text-amber-900",
      )}
    >
      {children}
    </div>
  );
}

export function Memuat({ teks = "Memuat…" }: { teks?: string }) {
  return (
    <div className="flex items-center gap-2 py-8 text-sm text-slate-500" role="status">
      <Loader2 className="size-4 animate-spin" aria-hidden /> {teks}
    </div>
  );
}

export function Kosong({ children }: { children: ReactNode }) {
  return <p className="py-6 text-center text-sm text-slate-500">{children}</p>;
}

export function Kolom({
  label,
  galat,
  bantuan,
  wajib,
  children,
  id,
}: {
  label: string;
  galat?: string;
  bantuan?: ReactNode;
  wajib?: boolean;
  children: (id: string, describedBy?: string) => ReactNode;
  id?: string;
}) {
  const auto = useId();
  const idIsian = id ?? auto;
  const idInfo = `${idIsian}-info`;
  return (
    <div className="space-y-1">
      <label id={`${idIsian}-label`} htmlFor={idIsian} className="block text-sm font-medium text-slate-700">
        {label} {wajib && <span className="text-red-600" aria-hidden>*</span>}
      </label>
      {children(idIsian, galat || bantuan ? idInfo : undefined)}
      {galat ? (
        <p id={idInfo} className="text-xs text-red-600">{galat}</p>
      ) : bantuan ? (
        <p id={idInfo} className="text-xs text-slate-500">{bantuan}</p>
      ) : null}
    </div>
  );
}

const kelasIsian =
  "block w-full rounded-lg border border-slate-300 bg-white px-3 py-2 text-sm text-slate-800 placeholder:text-slate-400 focus:border-utama-500 focus:outline-none focus:ring-2 focus:ring-utama-500/20 disabled:bg-slate-100";

export const Isian = forwardRef<HTMLInputElement, InputHTMLAttributes<HTMLInputElement> & { salah?: boolean }>(
  function Isian({ className, salah, ...p }, ref) {
    return <input ref={ref} {...p} aria-invalid={salah || undefined} className={clsx(kelasIsian, salah && "border-red-400", className)} />;
  },
);

export function Pilihan({ className, salah, ...p }: SelectHTMLAttributes<HTMLSelectElement> & { salah?: boolean }) {
  return <select {...p} aria-invalid={salah || undefined} className={clsx(kelasIsian, "pr-8", salah && "border-red-400", className)} />;
}

export function Teks({ className, ...p }: TextareaHTMLAttributes<HTMLTextAreaElement>) {
  return <textarea {...p} className={clsx(kelasIsian, "min-h-24", className)} />;
}

/** Dialog modal berbasis <dialog> (fokus & Esc ditangani peramban). */
export function Dialog({
  buka,
  tutup,
  judul,
  children,
  kaki,
}: {
  buka: boolean;
  tutup: () => void;
  judul: string;
  children: ReactNode;
  kaki?: ReactNode;
}) {
  const ref = useRef<HTMLDialogElement>(null);
  useEffect(() => {
    const d = ref.current;
    if (!d) return;
    if (buka && !d.open) d.showModal();
    if (!buka && d.open) d.close();
  }, [buka]);
  return (
    <dialog
      ref={ref}
      onClose={tutup}
      aria-labelledby="judul-dialog"
      className="m-auto w-[calc(100%-2rem)] max-w-lg rounded-xl p-0 shadow-xl"
    >
      <div className="flex items-center justify-between border-b border-slate-100 px-4 py-3">
        <h2 id="judul-dialog" className="text-base font-semibold">{judul}</h2>
        <button type="button" onClick={tutup} className="rounded p-1 text-slate-500 hover:bg-slate-100" aria-label="Tutup">
          <X className="size-4" />
        </button>
      </div>
      <div className="space-y-3 px-4 py-4 text-sm">{children}</div>
      {kaki && <div className="flex flex-wrap justify-end gap-2 border-t border-slate-100 px-4 py-3">{kaki}</div>}
    </dialog>
  );
}

export function Judul({ children, sub, aksi }: { children: ReactNode; sub?: ReactNode; aksi?: ReactNode }) {
  return (
    <div className="mb-5 flex flex-wrap items-start justify-between gap-3">
      <div className="min-w-0">
        <h1 className="text-xl font-semibold text-slate-900 sm:text-2xl">{children}</h1>
        {sub && <div className="mt-1 text-sm text-slate-500">{sub}</div>}
      </div>
      {aksi && <div className="flex flex-wrap gap-2">{aksi}</div>}
    </div>
  );
}
