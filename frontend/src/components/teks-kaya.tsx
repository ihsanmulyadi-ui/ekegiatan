"use client";

import { Bold, Italic, List, ListOrdered, Underline } from "lucide-react";
import { Fragment, useEffect, useRef } from "react";
import { bersihkanHtml, uraiHtml, type Potongan } from "@/lib/teks-kaya";

function Potong({ ps }: { ps: Potongan[] }) {
  return (
    <>
      {ps.map((p, i) => {
        if (p.br) return <br key={i} />;
        let n: React.ReactNode = p.x;
        if (p.u) n = <u>{n}</u>;
        if (p.i) n = <em>{n}</em>;
        if (p.b) n = <strong>{n}</strong>;
        return <Fragment key={i}>{n}</Fragment>;
      })}
    </>
  );
}

/** Menampilkan teks kaya tanpa dangerouslySetInnerHTML. */
export function TampilTeksKaya({ html, kosong = "—" }: { html: string; kosong?: string }) {
  const blok = uraiHtml(html);
  if (blok.length === 0) return <p className="text-sm italic text-slate-400">{kosong}</p>;
  return (
    <div className="isi-kaya text-sm leading-relaxed text-slate-700">
      {blok.map((b, i) =>
        b.t === "p" ? (
          <p key={i}><Potong ps={b.isi} /></p>
        ) : b.t === "ol" ? (
          <ol key={i}>{b.butir.map((x, j) => <li key={j}><Potong ps={x} /></li>)}</ol>
        ) : (
          <ul key={i}>{b.butir.map((x, j) => <li key={j}><Potong ps={x} /></li>)}</ul>
        ),
      )}
    </div>
  );
}

/**
 * Editor teks kaya sederhana: tebal, miring, garis bawah, daftar bernomor/berpoin.
 * Isi selalu dibersihkan (daftar putih) sebelum dikirim; backend menyaring ulang.
 */
export function EditorTeksKaya({
  id,
  nilai,
  ubah,
  placeholder,
  salah,
  describedBy,
}: {
  id: string;
  nilai: string;
  ubah: (html: string) => void;
  placeholder?: string;
  salah?: boolean;
  describedBy?: string;
}) {
  const ref = useRef<HTMLDivElement>(null);
  const terakhir = useRef<string>("");

  useEffect(() => {
    const el = ref.current;
    if (!el) return;
    if (nilai !== terakhir.current) {
      const bersih = bersihkanHtml(nilai);
      el.innerHTML = bersih; // HTML dibangun ulang dari blok + teks di-escape
      terakhir.current = nilai;
    }
  }, [nilai]);

  const perintah = (cmd: string) => {
    ref.current?.focus();
    document.execCommand(cmd, false);
    kirim();
  };
  const kirim = () => {
    const el = ref.current;
    if (!el) return;
    const bersih = bersihkanHtml(el.innerHTML);
    terakhir.current = bersih;
    ubah(bersih);
  };

  const tombol = [
    { cmd: "bold", label: "Tebal", ikon: Bold },
    { cmd: "italic", label: "Miring", ikon: Italic },
    { cmd: "underline", label: "Garis bawah", ikon: Underline },
    { cmd: "insertOrderedList", label: "Daftar bernomor", ikon: ListOrdered },
    { cmd: "insertUnorderedList", label: "Daftar berpoin", ikon: List },
  ];

  return (
    <div className={`rounded-lg border bg-white ${salah ? "border-red-400" : "border-slate-300"} focus-within:border-utama-500 focus-within:ring-2 focus-within:ring-utama-500/20`}>
      <div className="flex gap-0.5 border-b border-slate-200 px-1.5 py-1" role="toolbar" aria-label="Format teks">
        {tombol.map(({ cmd, label, ikon: Ikon }) => (
          <button
            key={cmd}
            type="button"
            title={label}
            aria-label={label}
            onMouseDown={(e) => e.preventDefault()}
            onClick={() => perintah(cmd)}
            className="rounded p-1.5 text-slate-600 hover:bg-slate-100"
          >
            <Ikon className="size-4" />
          </button>
        ))}
      </div>
      <div
        id={id}
        ref={ref}
        role="textbox"
        aria-multiline="true"
        aria-labelledby={`${id}-label`}
        aria-invalid={salah || undefined}
        aria-describedby={describedBy}
        contentEditable
        suppressContentEditableWarning
        data-placeholder={placeholder}
        onInput={kirim}
        onBlur={kirim}
        onPaste={(e) => {
          e.preventDefault();
          document.execCommand("insertText", false, e.clipboardData.getData("text/plain"));
        }}
        className="editor-kaya max-h-96 overflow-y-auto px-3 py-2 text-sm leading-relaxed focus:outline-none"
      />
    </div>
  );
}
