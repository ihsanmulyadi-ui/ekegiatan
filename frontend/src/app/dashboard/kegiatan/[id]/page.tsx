"use client";

import clsx from "clsx";
import {
  CalendarDays,
  Check,
  CheckCircle2,
  Circle,
  Clock,
  Download,
  FileDown,
  FilePenLine,
  MapPin,
  Pencil,
  Send,
  Trash2,
  XCircle,
} from "lucide-react";
import Link from "next/link";
import { useParams, useRouter, useSearchParams } from "next/navigation";
import { Suspense, useState } from "react";
import { DaftarBerkas } from "@/components/berkas";
import { LencanaStatus } from "@/components/kegiatan-umum";
import { TampilTeksKaya } from "@/components/teks-kaya";
import { Dialog, Judul, Kartu, Kolom, Memuat, Pesan, Teks, Tombol } from "@/components/ui";
import { adaBawah, persetujuanBerlaku } from "@/lib/alur";
import { api, GalatApi, pesanGalat } from "@/lib/api";
import { urlApi } from "@/lib/base-path";
import { hariTanggal, namaTingkat, rupiah, tanggal, waktuWib } from "@/lib/format";
import { useData } from "@/lib/gunakan-data";
import type { KegiatanDetail, Riwayat } from "@/lib/types";

const LABEL_KEPUTUSAN: Record<Riwayat["keputusan"], string> = {
  diajukan: "Mengajukan",
  setujui: "Menyetujui",
  revisi: "Meminta revisi",
  tolak: "Menolak",
  dibatalkan: "Membatalkan",
};

function Bagian({ judul, children }: { judul: string; children: React.ReactNode }) {
  return (
    <div>
      <h3 className="mb-1.5 text-xs font-semibold tracking-wide text-slate-500 uppercase">{judul}</h3>
      {children}
    </div>
  );
}

function AlurPersetujuan({ k, riwayat }: { k: KegiatanDetail; riwayat: Riwayat[] }) {
  const tahapTampil: ("tor" | "laporan")[] = ["menunggu_laporan", "revisi_laporan", "selesai"].includes(k.status) ? ["tor", "laporan"] : ["tor"];
  return (
    <div className="space-y-4">
      {tahapTampil.map((tahap) => {
        const berlaku = persetujuanBerlaku(riwayat, tahap);
        const sudahDiajukan = riwayat.some((r) => r.tahap === tahap && r.keputusan === "diajukan");
        const urutan = [...k.penyetuju].sort((a, b) => b.tingkat - a.tingkat);
        const tampilDekan = !urutan.some((p) => p.tingkat === 1);
        return (
          <div key={tahap}>
            <div className="mb-2 text-xs font-semibold tracking-wide text-slate-500 uppercase">Persetujuan {tahap === "tor" ? "TOR" : "laporan"}</div>
            <ol className="space-y-2">
              {urutan.map((p) => {
                const ok = berlaku.get(p.tingkat);
                const tunggu = k.menunggu?.tahap === tahap && k.menunggu.tingkat === p.tingkat;
                return (
                  <li key={p.tingkat} className="flex gap-2.5">
                    <span className="mt-0.5">
                      {ok ? <CheckCircle2 className="size-4.5 text-utama-600" aria-label="Disetujui" /> : tunggu ? <Clock className="size-4.5 text-sky-600" aria-label="Menunggu" /> : <Circle className="size-4.5 text-slate-300" aria-label="Belum" />}
                    </span>
                    <span className="min-w-0 text-sm">
                      <span className="block font-medium text-slate-800">{p.user.nama}</span>
                      <span className="block text-xs text-slate-500">{p.jabatan}</span>
                      {ok ? (
                        <span className="block text-xs text-utama-700">Disetujui {waktuWib(ok)}</span>
                      ) : tunggu ? (
                        <span className="block text-xs text-sky-700">Sedang menunggu keputusan</span>
                      ) : null}
                    </span>
                  </li>
                );
              })}
              {tampilDekan && (
                <li className="flex gap-2.5 text-sm text-slate-500">
                  <Circle className="mt-0.5 size-4.5 text-slate-300" aria-hidden />
                  <span>Dekan (ditetapkan saat diajukan)</span>
                </li>
              )}
            </ol>
            {!sudahDiajukan && tahap === "tor" && <p className="mt-2 text-xs text-slate-400">TOR belum diajukan.</p>}
          </div>
        );
      })}
    </div>
  );
}

function DialogKeputusan({ k, buka, tutup, selesai }: { k: KegiatanDetail; buka: boolean; tutup: () => void; selesai: (d: KegiatanDetail) => void }) {
  const [kep, setKep] = useState<"setujui" | "revisi" | "tolak">("setujui");
  const [catatan, setCatatan] = useState("");
  const [kembali, setKembali] = useState<"saya" | "bawah" | "">("");
  const [galat, setGalat] = useState<string | null>(null);
  const [proses, setProses] = useState(false);
  const tahap = k.menunggu?.tahap ?? "tor";
  const tingkat = k.menunggu?.tingkat ?? 0;
  const bawah = adaBawah(tingkat, k.penyetuju.map((p) => p.tingkat));
  const label = tahap === "tor" ? "TOR" : "laporan";

  const kirim = async () => {
    setGalat(null);
    if (kep !== "setujui" && !catatan.trim()) return setGalat("Tulis catatan untuk pengaju.");
    if (kep === "revisi" && bawah && !kembali) return setGalat("Pilih jalur pemeriksaan setelah revisi.");
    setProses(true);
    try {
      const d = await api.post<KegiatanDetail>(`/api/kegiatan/${k.id}/keputusan`, {
        tahap,
        keputusan: kep,
        catatan,
        kembali_ke: kep === "revisi" && bawah ? kembali : null,
        versi: k.versi,
      });
      selesai(d);
    } catch (e) {
      setGalat(pesanGalat(e));
    } finally {
      setProses(false);
    }
  };

  const opsi = [
    { k: "setujui" as const, label: `Setujui ${label}`, ikon: Check, kelas: "peer-checked:border-utama-500 peer-checked:bg-utama-50" },
    { k: "revisi" as const, label: "Minta revisi", ikon: FilePenLine, kelas: "peer-checked:border-amber-500 peer-checked:bg-amber-50" },
    ...(tahap === "tor" ? [{ k: "tolak" as const, label: "Tolak", ikon: XCircle, kelas: "peer-checked:border-red-500 peer-checked:bg-red-50" }] : []),
  ];

  return (
    <Dialog
      buka={buka}
      tutup={tutup}
      judul={`Keputusan ${label} — ${namaTingkat(tingkat)}`}
      kaki={
        <>
          <Tombol varian="kedua" onClick={tutup}>Batal</Tombol>
          <Tombol varian={kep === "tolak" ? "bahaya" : kep === "revisi" ? "peringatan" : "utama"} memuat={proses} onClick={() => void kirim()}>
            Kirim keputusan
          </Tombol>
        </>
      }
    >
      <p className="text-slate-600">{k.nama}</p>
      <fieldset>
        <legend className="sr-only">Keputusan</legend>
        <div className="grid gap-2 sm:grid-cols-3">
          {opsi.map((o) => (
            <label key={o.k} className="cursor-pointer">
              <input type="radio" name="keputusan" value={o.k} checked={kep === o.k} onChange={() => setKep(o.k)} className="peer sr-only" />
              <span className={clsx("flex items-center gap-2 rounded-lg border border-slate-200 px-3 py-2 font-medium peer-focus-visible:ring-2 peer-focus-visible:ring-utama-500", o.kelas)}>
                <o.ikon className="size-4" aria-hidden /> {o.label}
              </span>
            </label>
          ))}
        </div>
      </fieldset>
      {kep === "revisi" && bawah && (
        <fieldset className="rounded-lg border border-amber-200 bg-amber-50/60 p-3">
          <legend className="px-1 text-sm font-medium text-amber-900">Setelah pengaju memperbaiki, pemeriksaan dilanjutkan oleh…</legend>
          <label className="mt-1 flex cursor-pointer items-start gap-2">
            <input type="radio" name="kembali" checked={kembali === "saya"} onChange={() => setKembali("saya")} className="mt-1" />
            <span><strong>Hanya saya</strong><span className="block text-xs text-slate-600">Langsung kembali ke Anda. Persetujuan pejabat di bawah Anda tetap berlaku.</span></span>
          </label>
          <label className="mt-2 flex cursor-pointer items-start gap-2">
            <input type="radio" name="kembali" checked={kembali === "bawah"} onChange={() => setKembali("bawah")} className="mt-1" />
            <span><strong>Ulang dari pejabat di bawah saya</strong><span className="block text-xs text-slate-600">Semua pejabat di bawah Anda memeriksa ulang dari awal.</span></span>
          </label>
        </fieldset>
      )}
      <Kolom label={kep === "setujui" ? "Catatan (opsional)" : "Catatan untuk pengaju"} wajib={kep !== "setujui"}>
        {(id) => <Teks id={id} value={catatan} onChange={(e) => setCatatan(e.target.value)} maxLength={2000} />}
      </Kolom>
      {galat && <Pesan>{galat}</Pesan>}
    </Dialog>
  );
}

function Detail() {
  const { id } = useParams<{ id: string }>();
  const sp = useSearchParams();
  const router = useRouter();
  const { data: k, setData, galat, memuat, muatUlang } = useData<KegiatanDetail>(`/api/kegiatan/${id}`);
  const riwayat = useData<Riwayat[]>(`/api/kegiatan/${id}/riwayat`);
  const [dialog, setDialog] = useState<null | "keputusan" | "batal">(null);
  const [alasan, setAlasan] = useState("");
  const [proses, setProses] = useState(false);
  const [pesan, setPesan] = useState<{ jenis: "galat" | "berhasil"; teks: React.ReactNode } | null>(
    sp.get("disimpan") ? { jenis: "berhasil", teks: "Perubahan tersimpan." } : null,
  );

  if (memuat) return <Memuat />;
  if (galat || !k) return <Pesan>{galat ?? "Kegiatan tidak ditemukan."}</Pesan>;
  const bisa = (a: string) => k.aksi.includes(a as never);
  const segarkan = (d?: KegiatanDetail) => {
    if (d) setData(d);
    else muatUlang();
    riwayat.muatUlang();
  };

  const jalankan = async (fn: () => Promise<KegiatanDetail | void>, berhasil: string) => {
    setProses(true);
    setPesan(null);
    try {
      const d = await fn();
      segarkan(d || undefined);
      setPesan({ jenis: "berhasil", teks: berhasil });
    } catch (e) {
      let teks: React.ReactNode = pesanGalat(e);
      if (e instanceof GalatApi && e.details) {
        if (e.kode === "BEBAN_PENUH") {
          const peg = (e.details.pegawai as { nama: string; aktif: number; batas: number }[]) ?? [];
          teks = (
            <>
              {pesanGalat(e)}
              <ul className="mt-1 list-disc pl-5">{peg.map((p) => <li key={p.nama}>{p.nama} — {p.aktif} aktif, batas {p.batas}</li>)}</ul>
            </>
          );
        } else {
          teks = (
            <>
              {pesanGalat(e)}
              <ul className="mt-1 list-disc pl-5">{Object.values(e.details).map((v, i) => <li key={i}>{String(v)}</li>)}</ul>
            </>
          );
        }
      }
      setPesan({ jenis: "galat", teks });
    } finally {
      setProses(false);
      window.scrollTo({ top: 0, behavior: "smooth" });
    }
  };

  const laporanAda = ["menunggu_laporan", "revisi_laporan", "selesai"].includes(k.status);
  const terlihatLaporan = laporanAda || k.laporan.capaian || k.laporan.evaluasi;

  return (
    <>
      <Judul
        sub={
          <span className="flex flex-wrap items-center gap-x-4 gap-y-1">
            <LencanaStatus status={k.status} fase={k.fase} />
            <span className="inline-flex items-center gap-1"><CalendarDays className="size-4" aria-hidden />{k.mulai === k.selesai ? hariTanggal(k.mulai) : `${tanggal(k.mulai)} – ${tanggal(k.selesai)}`}, {k.jam_mulai}–{k.jam_selesai} WIB</span>
            <span className="inline-flex items-center gap-1"><MapPin className="size-4" aria-hidden />{k.tempat}</span>
          </span>
        }
        aksi={
          <>
            {(bisa("setujui") || bisa("revisi")) && (
              <Tombol onClick={() => setDialog("keputusan")}><Check className="size-4" aria-hidden /> Beri keputusan</Tombol>
            )}
            {bisa("ubah") && (
              <Link href={`/dashboard/kegiatan/${k.id}/ubah`} className="inline-flex items-center gap-1.5 rounded-lg border border-slate-300 bg-white px-3.5 py-2 text-sm font-medium text-slate-700 hover:bg-slate-50">
                <Pencil className="size-4" aria-hidden /> Ubah
              </Link>
            )}
            {bisa("ajukan") && (
              <Tombol memuat={proses} onClick={() => void jalankan(() => api.post<KegiatanDetail>(`/api/kegiatan/${k.id}/ajukan`, { versi: k.versi }), "TOR berhasil diajukan. Penyetuju telah diberi notifikasi.")}>
                <Send className="size-4" aria-hidden /> {k.status === "revisi_tor" ? "Ajukan ulang" : "Ajukan TOR"}
              </Tombol>
            )}
            {bisa("isi_laporan") && (
              <Link href={`/dashboard/kegiatan/${k.id}/laporan`} className="inline-flex items-center gap-1.5 rounded-lg bg-utama-600 px-3.5 py-2 text-sm font-medium text-white hover:bg-utama-700">
                <FilePenLine className="size-4" aria-hidden /> {k.status === "revisi_laporan" ? "Perbaiki laporan" : "Isi laporan"}
              </Link>
            )}
          </>
        }
      >
        {k.nama}
      </Judul>

      <div className="mb-4 space-y-2">
        {pesan && <Pesan jenis={pesan.jenis}>{pesan.teks}</Pesan>}
        {k.revisi && (
          <Pesan jenis="peringatan">
            <strong>{k.revisi.oleh.nama}</strong> meminta revisi {k.revisi.tahap === "tor" ? "TOR" : "laporan"}: {k.revisi.catatan}
            <span className="mt-1 block text-xs">
              Setelah diajukan ulang, pemeriksaan {k.revisi.kembali_ke === "bawah" ? "dimulai lagi dari pejabat pertama" : "langsung kembali ke pejabat tersebut"}.
            </span>
          </Pesan>
        )}
        {k.menunggu && (
          <Pesan jenis="info">
            Menunggu persetujuan {k.menunggu.tahap === "tor" ? "TOR" : "laporan"} dari <strong>{namaTingkat(k.menunggu.tingkat)}</strong>
            {k.menunggu.penyetuju ? ` (${k.menunggu.penyetuju.nama})` : ""}.
          </Pesan>
        )}
        {k.status === "dibatalkan" && k.alasan_batal && <Pesan jenis="peringatan">Kegiatan dibatalkan. Alasan: {k.alasan_batal}</Pesan>}
        {k.status === "ditolak" && <Pesan>TOR ditolak. Lihat catatan pada riwayat persetujuan.</Pesan>}
        {k.fase === "perlu_laporan" && bisa("isi_laporan") && <Pesan jenis="info">Kegiatan telah berlangsung. Silakan isi dan ajukan laporan.</Pesan>}
      </div>

      <div className="grid gap-5 lg:grid-cols-3">
        <div className="space-y-5 lg:col-span-2">
          <Kartu judul="Isi TOR">
            <div className="space-y-4">
              <Bagian judul="Pendahuluan"><TampilTeksKaya html={k.pendahuluan} /></Bagian>
              <Bagian judul="Tujuan"><TampilTeksKaya html={k.tujuan} /></Bagian>
              <Bagian judul="Bentuk kegiatan"><TampilTeksKaya html={k.bentuk_kegiatan} /></Bagian>
              <Bagian judul="Penutup"><TampilTeksKaya html={k.penutup} /></Bagian>
            </div>
          </Kartu>
          <Kartu judul={`Susunan panitia (${k.panitia.length})`}>
            {k.panitia.length === 0 ? <p className="text-sm text-slate-400">Belum diisi.</p> : (
              <dl className="grid gap-x-4 gap-y-1.5 text-sm sm:grid-cols-[12rem_1fr]">
                {k.panitia.map((p, i) => (
                  <div key={i} className="contents">
                    <dt className="text-slate-500">{p.posisi.nama}</dt>
                    <dd className="font-medium text-slate-800">{p.user.nama}</dd>
                  </div>
                ))}
              </dl>
            )}
          </Kartu>
          <Kartu judul="Jadwal kegiatan">
            <div className="overflow-x-auto">
              <table className="w-full min-w-[32rem] text-sm">
                <thead><tr className="border-b border-slate-200 text-left text-xs text-slate-500"><th className="py-2 pr-3 font-medium">Tanggal</th><th className="py-2 pr-3 font-medium">Jam</th><th className="py-2 pr-3 font-medium">Kegiatan</th><th className="py-2 font-medium">Keterangan</th></tr></thead>
                <tbody>
                  {k.rundown.map((r) => (
                    <tr key={r.id} className="border-b border-slate-100"><td className="py-2 pr-3 whitespace-nowrap">{tanggal(r.tanggal, true)}</td><td className="py-2 pr-3">{r.jam}</td><td className="py-2 pr-3">{r.kegiatan}</td><td className="py-2 text-slate-500">{r.keterangan}</td></tr>
                  ))}
                </tbody>
              </table>
            </div>
          </Kartu>
          <Kartu judul="Rencana anggaran biaya">
            <div className="overflow-x-auto">
              <table className="w-full min-w-[32rem] text-sm">
                <thead><tr className="border-b border-slate-200 text-left text-xs text-slate-500"><th className="py-2 pr-3 font-medium">Komponen</th><th className="py-2 pr-3 font-medium">Volume</th><th className="py-2 pr-3 text-right font-medium">Harga satuan</th><th className="py-2 text-right font-medium">Jumlah</th></tr></thead>
                <tbody>
                  {k.anggaran.map((a) => (
                    <tr key={a.id} className="border-b border-slate-100"><td className="py-2 pr-3">{a.komponen}</td><td className="py-2 pr-3">{a.volume}</td><td className="py-2 pr-3 text-right">{rupiah(a.harga_satuan)}</td><td className="py-2 text-right">{rupiah(a.jumlah)}</td></tr>
                  ))}
                </tbody>
                <tfoot><tr><td colSpan={3} className="py-2 pr-3 text-right font-semibold">Total</td><td className="py-2 text-right font-semibold">{rupiah(k.total_anggaran)}</td></tr></tfoot>
              </table>
            </div>
          </Kartu>
          {terlihatLaporan && (
            <Kartu judul="Laporan kegiatan">
              <div className="space-y-4">
                <Bagian judul="Hasil / capaian"><TampilTeksKaya html={k.laporan.capaian} /></Bagian>
                <Bagian judul="Evaluasi dan tindak lanjut"><TampilTeksKaya html={k.laporan.evaluasi} /></Bagian>
                <Bagian judul="Penutup"><TampilTeksKaya html={k.laporan.penutup_laporan} /></Bagian>
              </div>
            </Kartu>
          )}
        </div>

        <div className="space-y-5">
          <Kartu judul="Dokumen PDF">
            <div className="space-y-2">
              <div className="flex flex-wrap gap-2">
                <a href={urlApi(`/api/kegiatan/${k.id}/dokumen/tor.pdf`)} target="_blank" rel="noopener" className="inline-flex flex-1 items-center justify-center gap-1.5 rounded-lg border border-slate-300 px-3 py-2 text-sm font-medium hover:bg-slate-50">
                  <FileDown className="size-4" aria-hidden /> Lihat TOR
                </a>
                <a href={urlApi(`/api/kegiatan/${k.id}/dokumen/tor.pdf?unduh=1`)} className="inline-flex items-center justify-center rounded-lg border border-slate-300 px-3 py-2 hover:bg-slate-50" aria-label="Unduh PDF TOR">
                  <Download className="size-4" />
                </a>
              </div>
              {laporanAda && (
                <div className="flex flex-wrap gap-2">
                  <a href={urlApi(`/api/kegiatan/${k.id}/dokumen/laporan.pdf`)} target="_blank" rel="noopener" className="inline-flex flex-1 items-center justify-center gap-1.5 rounded-lg border border-slate-300 px-3 py-2 text-sm font-medium hover:bg-slate-50">
                    <FileDown className="size-4" aria-hidden /> Lihat laporan
                  </a>
                  <a href={urlApi(`/api/kegiatan/${k.id}/dokumen/laporan.pdf?unduh=1`)} className="inline-flex items-center justify-center rounded-lg border border-slate-300 px-3 py-2 hover:bg-slate-50" aria-label="Unduh PDF laporan">
                    <Download className="size-4" />
                  </a>
                </div>
              )}
              <p className="text-[11px] text-slate-400">PDF dibuat otomatis berikut lembar pengesahan dan stempel persetujuan elektronik.</p>
            </div>
          </Kartu>
          <Kartu judul="Alur persetujuan">
            <AlurPersetujuan k={k} riwayat={riwayat.data ?? []} />
          </Kartu>
          <Kartu judul="Berkas">
            <div className="space-y-5">
              <DaftarBerkas kegiatanId={k.id} jenis="sk" label="SK panitia" tunggal berkas={k.berkas} bolehUnggah={bisa("unggah_sk")} bolehHapus={bisa("unggah_sk")} berubah={() => segarkan()} />
              <DaftarBerkas kegiatanId={k.id} jenis="lampiran_tor" label="Lampiran TOR" berkas={k.berkas} bolehUnggah={bisa("unggah_lampiran_tor")} bolehHapus={bisa("unggah_lampiran_tor")} berubah={() => segarkan()} />
              {terlihatLaporan && (
                <DaftarBerkas kegiatanId={k.id} jenis="lampiran_laporan" label="Lampiran laporan" berkas={k.berkas} bolehUnggah={bisa("unggah_lampiran_laporan")} bolehHapus={bisa("unggah_lampiran_laporan")} berubah={() => segarkan()} />
              )}
            </div>
          </Kartu>
          <Kartu judul="Riwayat">
            {riwayat.data && riwayat.data.length > 0 ? (
              <ol className="relative space-y-3 border-l border-slate-200 pl-4">
                {[...riwayat.data].reverse().map((r) => (
                  <li key={r.id} className="text-sm">
                    <span className={clsx("absolute -left-1.5 mt-1.5 size-3 rounded-full ring-2 ring-white", r.keputusan === "setujui" ? "bg-utama-500" : r.keputusan === "revisi" ? "bg-amber-500" : r.keputusan === "tolak" || r.keputusan === "dibatalkan" ? "bg-red-500" : "bg-sky-500")} aria-hidden />
                    <span className="block"><strong className="font-medium">{r.oleh.nama}</strong> {LABEL_KEPUTUSAN[r.keputusan].toLowerCase()} {r.tahap === "tor" ? "TOR" : "laporan"}{r.tingkat ? ` (${namaTingkat(r.tingkat)})` : ""}</span>
                    {r.catatan && <span className="mt-0.5 block rounded bg-slate-50 px-2 py-1 text-xs text-slate-600">“{r.catatan}”</span>}
                    {r.kembali_ke && <span className="block text-xs text-slate-500">Jalur: {r.kembali_ke === "saya" ? "kembali langsung ke pejabat ini" : "ulang dari pejabat di bawahnya"}</span>}
                    <span className="block text-[11px] text-slate-400">{waktuWib(r.waktu)}</span>
                  </li>
                ))}
              </ol>
            ) : (
              <p className="text-sm text-slate-400">Belum ada riwayat.</p>
            )}
          </Kartu>
          <Kartu>
            <dl className="space-y-1 text-xs text-slate-500">
              <div>Pengaju: <span className="text-slate-700">{k.pengaju.nama}</span></div>
              <div>Dibuat: {waktuWib(k.dibuat)}</div>
              <div>Diperbarui: {waktuWib(k.diperbarui)}</div>
            </dl>
            <div className="mt-3 flex flex-wrap gap-2">
              {bisa("batalkan") && <Tombol varian="kedua" ukuran="kecil" onClick={() => setDialog("batal")}><XCircle className="size-3.5" aria-hidden /> Batalkan kegiatan</Tombol>}
              {bisa("hapus") && (
                <Tombol
                  varian="kedua"
                  ukuran="kecil"
                  className="text-red-700"
                  onClick={async () => {
                    if (!window.confirm("Hapus draf ini? Tindakan ini tidak bisa dibatalkan.")) return;
                    try {
                      await api.hapus(`/api/kegiatan/${k.id}?versi=${k.versi}`);
                      router.push("/dashboard/kegiatan");
                    } catch (e) {
                      setPesan({ jenis: "galat", teks: pesanGalat(e) });
                    }
                  }}
                >
                  <Trash2 className="size-3.5" aria-hidden /> Hapus draf
                </Tombol>
              )}
            </div>
          </Kartu>
        </div>
      </div>

      {dialog === "keputusan" && (
        <DialogKeputusan
          k={k}
          buka
          tutup={() => setDialog(null)}
          selesai={(d) => {
            setDialog(null);
            segarkan(d);
            setPesan({ jenis: "berhasil", teks: "Keputusan tersimpan dan pengaju telah diberi notifikasi." });
          }}
        />
      )}
      <Dialog
        buka={dialog === "batal"}
        tutup={() => setDialog(null)}
        judul="Batalkan kegiatan"
        kaki={
          <>
            <Tombol varian="kedua" onClick={() => setDialog(null)}>Kembali</Tombol>
            <Tombol
              varian="bahaya"
              memuat={proses}
              disabled={!alasan.trim()}
              onClick={() => {
                setDialog(null);
                void jalankan(() => api.post<KegiatanDetail>(`/api/kegiatan/${k.id}/batalkan`, { alasan, versi: k.versi }), "Kegiatan dibatalkan.");
              }}
            >
              Batalkan kegiatan
            </Tombol>
          </>
        }
      >
        <p>Kegiatan yang dibatalkan tidak bisa diaktifkan kembali. Penyetuju dan panitia akan diberi notifikasi.</p>
        <Kolom label="Alasan pembatalan" wajib>
          {(id) => <Teks id={id} value={alasan} onChange={(e) => setAlasan(e.target.value)} maxLength={1000} />}
        </Kolom>
      </Dialog>
    </>
  );
}

export default function HalamanDetail() {
  return (
    <Suspense fallback={<Memuat />}>
      <Detail />
    </Suspense>
  );
}
