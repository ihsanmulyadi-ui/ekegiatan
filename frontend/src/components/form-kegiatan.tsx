"use client";

import { Plus, Trash2, UserRound } from "lucide-react";
import { useRouter } from "next/navigation";
import { useEffect, useRef, useState } from "react";
import { api, GalatApi, pesanGalat } from "@/lib/api";
import { useAuth } from "@/lib/auth-context";
import { angkaDariTeks, ribuan, rupiah } from "@/lib/format";
import { useData } from "@/lib/gunakan-data";
import type { Kandidat, KegiatanDetail, PegawaiRef, Posisi } from "@/lib/types";
import { EditorTeksKaya } from "./teks-kaya";
import { Isian, Kartu, Kolom, Memuat, Pesan, Pilihan, Tombol } from "./ui";

interface BarisPanitia {
  kunci: string;
  posisi_id: string;
  pegawai: { id: string; nama: string; nik?: string | null; aktif?: number; batas?: number } | null;
}
interface BarisRundown {
  kunci: string;
  tanggal: string;
  jam: string;
  kegiatan: string;
  keterangan: string;
}
interface BarisAnggaran {
  kunci: string;
  komponen: string;
  volume: string;
  harga_satuan: number;
  jumlah: number;
}

let urut = 0;
const kunciBaru = () => `b${++urut}`;

function PilihPegawai({
  id,
  nilai,
  ubah,
  salah,
}: {
  id: string;
  nilai: BarisPanitia["pegawai"];
  ubah: (p: BarisPanitia["pegawai"]) => void;
  salah?: boolean;
}) {
  const [q, setQ] = useState("");
  const [buka, setBuka] = useState(false);
  const [hasil, setHasil] = useState<PegawaiRef[]>([]);
  const [sorot, setSorot] = useState(0);
  const ref = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (!buka) return;
    const t = setTimeout(() => {
      api
        .get<PegawaiRef[]>(`/api/referensi/pegawai?per_halaman=15&q=${encodeURIComponent(q)}`)
        .then((r) => {
          setHasil(r);
          setSorot(0);
        })
        .catch(() => setHasil([]));
    }, 250);
    return () => clearTimeout(t);
  }, [q, buka]);

  useEffect(() => {
    const klik = (e: MouseEvent) => {
      if (ref.current && !ref.current.contains(e.target as Node)) setBuka(false);
    };
    document.addEventListener("mousedown", klik);
    return () => document.removeEventListener("mousedown", klik);
  }, []);

  const pilih = (p: PegawaiRef) => {
    ubah({ id: p.id, nama: p.nama, nik: p.nik, aktif: p.aktif_kegiatan, batas: p.batas });
    setBuka(false);
    setQ("");
  };

  if (nilai && !buka) {
    const penuh = nilai.aktif !== undefined && nilai.batas !== undefined && nilai.aktif >= nilai.batas;
    return (
      <button
        type="button"
        id={id}
        onClick={() => setBuka(true)}
        className={`flex w-full items-center gap-2 rounded-lg border px-3 py-2 text-left text-sm ${penuh ? "border-amber-300 bg-amber-50" : "border-slate-300 bg-white"} hover:border-utama-500`}
      >
        <UserRound className="size-4 shrink-0 text-slate-400" aria-hidden />
        <span className="min-w-0 flex-1 truncate">{nilai.nama}</span>
        {nilai.aktif !== undefined && (
          <span className={`shrink-0 text-xs ${penuh ? "font-semibold text-amber-800" : "text-slate-500"}`} title="Kegiatan aktif / batas">
            {nilai.aktif}/{nilai.batas}
          </span>
        )}
      </button>
    );
  }

  return (
    <div className="relative" ref={ref}>
      <Isian
        id={id}
        role="combobox"
        aria-expanded={buka}
        aria-autocomplete="list"
        aria-controls={`${id}-daftar`}
        salah={salah}
        autoFocus={!!nilai}
        placeholder="Ketik nama atau NIK pegawai…"
        value={q}
        onFocus={() => setBuka(true)}
        onChange={(e) => {
          setQ(e.target.value);
          setBuka(true);
        }}
        onKeyDown={(e) => {
          if (e.key === "ArrowDown") {
            e.preventDefault();
            setSorot((s) => Math.min(s + 1, hasil.length - 1));
          } else if (e.key === "ArrowUp") {
            e.preventDefault();
            setSorot((s) => Math.max(s - 1, 0));
          } else if (e.key === "Enter" && hasil[sorot]) {
            e.preventDefault();
            pilih(hasil[sorot]);
          } else if (e.key === "Escape") setBuka(false);
        }}
      />
      {buka && (
        <ul id={`${id}-daftar`} role="listbox" className="absolute z-20 mt-1 max-h-64 w-full overflow-y-auto rounded-lg border border-slate-200 bg-white py-1 shadow-lg">
          {hasil.length === 0 && <li className="px-3 py-2 text-sm text-slate-500">Tidak ada pegawai yang cocok.</li>}
          {hasil.map((p, i) => {
            const penuh = p.aktif_kegiatan >= p.batas;
            return (
              <li
                key={p.id}
                role="option"
                aria-selected={i === sorot}
                onMouseDown={(e) => {
                  e.preventDefault();
                  pilih(p);
                }}
                className={`flex cursor-pointer items-center justify-between gap-2 px-3 py-2 text-sm ${i === sorot ? "bg-utama-50" : ""}`}
              >
                <span className="min-w-0">
                  <span className="block truncate">{p.nama}</span>
                  <span className="block text-xs text-slate-500">{p.nik}</span>
                </span>
                <span className={`shrink-0 text-xs ${penuh ? "font-semibold text-amber-700" : "text-slate-500"}`}>
                  {p.aktif_kegiatan}/{p.batas} aktif{penuh ? " · penuh" : ""}
                </span>
              </li>
            );
          })}
        </ul>
      )}
    </div>
  );
}

function IsianRupiah({ id, nilai, ubah, label }: { id: string; nilai: number; ubah: (n: number) => void; label: string }) {
  return (
    <Isian
      id={id}
      aria-label={label}
      inputMode="numeric"
      value={nilai ? ribuan(nilai) : ""}
      placeholder="0"
      onChange={(e) => ubah(angkaDariTeks(e.target.value))}
      className="text-right"
    />
  );
}

type RefPenyetuju = { dekan: Kandidat | null; wadek: Kandidat[]; kaunit: Kandidat[] };

export function FormKegiatan({ awal }: { awal?: KegiatanDetail }) {
  const { profil } = useAuth();
  const posisi = useData<Posisi[]>("/api/referensi/posisi");
  const penyetuju = useData<RefPenyetuju>("/api/referensi/penyetuju");
  if (posisi.memuat || penyetuju.memuat || !profil) return <Memuat />;
  if (posisi.galat || penyetuju.galat) return <Pesan>{posisi.galat ?? penyetuju.galat}</Pesan>;
  return <IsiForm awal={awal} posisi={posisi.data ?? []} penyetuju={penyetuju.data} profil={profil} />;
}

function IsiForm({
  awal,
  posisi,
  penyetuju,
  profil,
}: {
  awal?: KegiatanDetail;
  posisi: Posisi[];
  penyetuju: RefPenyetuju | null;
  profil: { id: string; nama: string; nik: string };
}) {
  const router = useRouter();

  const [nama, setNama] = useState(awal?.nama ?? "");
  const [tempat, setTempat] = useState(awal?.tempat ?? "");
  const [mulai, setMulai] = useState(awal?.mulai ?? "");
  const [jamMulai, setJamMulai] = useState(awal?.jam_mulai ?? "08:00");
  const [selesai, setSelesai] = useState(awal?.selesai ?? "");
  const [jamSelesai, setJamSelesai] = useState(awal?.jam_selesai ?? "16:00");
  const [wadek, setWadek] = useState(awal?.penyetuju.find((p) => p.tingkat === 2)?.user.id ?? "");
  const [kaunit, setKaunit] = useState(awal?.penyetuju.find((p) => p.tingkat === 3)?.user.id ?? "");
  const [pendahuluan, setPendahuluan] = useState(awal?.pendahuluan ?? "");
  const [tujuan, setTujuan] = useState(awal?.tujuan ?? "");
  const [bentuk, setBentuk] = useState(awal?.bentuk_kegiatan ?? "");
  const [penutup, setPenutup] = useState(awal?.penutup ?? "");
  const [panitia, setPanitia] = useState<BarisPanitia[]>(() => {
    if (awal) {
      return awal.panitia.map((p) => ({ kunci: kunciBaru(), posisi_id: p.posisi.id, pegawai: { id: p.user.id, nama: p.user.nama, nik: p.user.nik } }));
    }
    // Formulir baru: pengaju otomatis menjadi Ketua (bisa diganti)
    const ketua = posisi.find((p) => p.sistem);
    return ketua ? [{ kunci: kunciBaru(), posisi_id: ketua.id, pegawai: { id: profil.id, nama: profil.nama, nik: profil.nik } }] : [];
  });
  const [rundown, setRundown] = useState<BarisRundown[]>(
    awal?.rundown.map((r) => ({ kunci: kunciBaru(), tanggal: r.tanggal, jam: r.jam, kegiatan: r.kegiatan, keterangan: r.keterangan })) ?? [
      { kunci: kunciBaru(), tanggal: "", jam: "08:00", kegiatan: "", keterangan: "" },
    ],
  );
  const [anggaran, setAnggaran] = useState<BarisAnggaran[]>(
    awal?.anggaran.map((a) => ({ kunci: kunciBaru(), komponen: a.komponen, volume: a.volume, harga_satuan: a.harga_satuan, jumlah: a.jumlah })) ?? [
      { kunci: kunciBaru(), komponen: "", volume: "", harga_satuan: 0, jumlah: 0 },
    ],
  );
  const [galat, setGalat] = useState<Record<string, string>>({});
  const [pesan, setPesan] = useState<string | null>(null);
  const [simpan, setSimpan] = useState(false);

  const g = (k: string) => galat[k];
  const total = anggaran.reduce((s, a) => s + (a.jumlah || 0), 0);

  async function kirim(e: React.FormEvent) {
    e.preventDefault();
    setSimpan(true);
    setGalat({});
    setPesan(null);
    const body = {
      nama,
      tempat,
      mulai,
      jam_mulai: jamMulai,
      selesai: selesai || mulai,
      jam_selesai: jamSelesai,
      pendahuluan,
      tujuan,
      bentuk_kegiatan: bentuk,
      penutup,
      penyetuju: { wadek_id: wadek || null, kaunit_id: kaunit || null },
      panitia: panitia.filter((p) => p.pegawai && p.posisi_id).map((p) => ({ posisi_id: p.posisi_id, user_id: p.pegawai!.id })),
      rundown: rundown
        .filter((r) => r.kegiatan.trim() || r.tanggal)
        .map((r) => ({ tanggal: r.tanggal || mulai, jam: r.jam, kegiatan: r.kegiatan, keterangan: r.keterangan })),
      anggaran: anggaran
        .filter((a) => a.komponen.trim() || a.jumlah)
        .map((a) => ({ komponen: a.komponen, volume: a.volume, harga_satuan: a.harga_satuan, jumlah: a.jumlah })),
      versi: awal?.versi,
    };
    if (!mulai) {
      setGalat({ mulai: "Wajib diisi." });
      setSimpan(false);
      return;
    }
    try {
      const d = awal
        ? await api.put<KegiatanDetail>(`/api/kegiatan/${awal.id}`, body)
        : await api.post<KegiatanDetail>("/api/kegiatan", body);
      router.push(`/dashboard/kegiatan/${d.id}?disimpan=1`);
    } catch (err) {
      if (err instanceof GalatApi && err.details) {
        const d: Record<string, string> = {};
        for (const [k, v] of Object.entries(err.details)) d[k] = String(v);
        setGalat(d);
      }
      setPesan(pesanGalat(err));
      window.scrollTo({ top: 0, behavior: "smooth" });
    } finally {
      setSimpan(false);
    }
  }

  const posisiAktif = posisi.filter((p) => p.aktif || panitia.some((x) => x.posisi_id === p.id));

  return (
    <form onSubmit={kirim} className="space-y-5" noValidate>
      {pesan && (
        <Pesan>
          {pesan}
          {Object.keys(galat).length > 0 && <span className="block text-xs">Kolom yang perlu diperbaiki ditandai merah.</span>}
        </Pesan>
      )}

      <Kartu judul="Identitas kegiatan">
        <div className="grid gap-4 sm:grid-cols-2">
          <div className="sm:col-span-2">
            <Kolom label="Nama kegiatan" wajib galat={g("nama")}>
              {(id, d) => <Isian id={id} aria-describedby={d} salah={!!g("nama")} value={nama} onChange={(e) => setNama(e.target.value)} maxLength={200} />}
            </Kolom>
          </div>
          <div className="sm:col-span-2">
            <Kolom label="Tempat" wajib galat={g("tempat")}>
              {(id, d) => <Isian id={id} aria-describedby={d} salah={!!g("tempat")} value={tempat} onChange={(e) => setTempat(e.target.value)} maxLength={200} />}
            </Kolom>
          </div>
          <div className="grid grid-cols-[1fr_8rem] gap-2">
            <Kolom label="Tanggal mulai" wajib galat={g("mulai")}>
              {(id, d) => <Isian id={id} type="date" aria-describedby={d} salah={!!g("mulai")} value={mulai} onChange={(e) => { setMulai(e.target.value); if (!selesai || selesai < e.target.value) setSelesai(e.target.value); }} />}
            </Kolom>
            <Kolom label="Jam" wajib galat={g("jam_mulai")}>
              {(id, d) => <Isian id={id} type="time" aria-describedby={d} value={jamMulai} onChange={(e) => setJamMulai(e.target.value)} />}
            </Kolom>
          </div>
          <div className="grid grid-cols-[1fr_8rem] gap-2">
            <Kolom label="Tanggal selesai" wajib galat={g("selesai")}>
              {(id, d) => <Isian id={id} type="date" aria-describedby={d} salah={!!g("selesai")} value={selesai} min={mulai} onChange={(e) => setSelesai(e.target.value)} />}
            </Kolom>
            <Kolom label="Jam" wajib galat={g("jam_selesai")}>
              {(id, d) => <Isian id={id} type="time" aria-describedby={d} salah={!!g("jam_selesai")} value={jamSelesai} onChange={(e) => setJamSelesai(e.target.value)} />}
            </Kolom>
          </div>
        </div>
      </Kartu>

      <Kartu judul="Pejabat penyetuju">
        <div className="grid gap-4 sm:grid-cols-3">
          <Kolom label="Ketua Unit (opsional)" galat={g("penyetuju.kaunit_id")} bantuan="Menyetujui pertama bila dipilih.">
            {(id, d) => (
              <Pilihan id={id} aria-describedby={d} salah={!!g("penyetuju.kaunit_id")} value={kaunit} onChange={(e) => setKaunit(e.target.value)}>
                <option value="">— Tanpa Ketua Unit —</option>
                {penyetuju?.kaunit.map((k) => <option key={k.id} value={k.id}>{k.jabatan} — {k.nama}</option>)}
              </Pilihan>
            )}
          </Kolom>
          <Kolom label="Wakil Dekan" wajib galat={g("penyetuju.wadek_id")}>
            {(id, d) => (
              <Pilihan id={id} aria-describedby={d} salah={!!g("penyetuju.wadek_id")} value={wadek} onChange={(e) => setWadek(e.target.value)}>
                <option value="">— Pilih Wakil Dekan —</option>
                {penyetuju?.wadek.map((k) => <option key={k.id} value={k.id}>{k.jabatan} — {k.nama}</option>)}
              </Pilihan>
            )}
          </Kolom>
          <Kolom label="Dekan" galat={g("penyetuju.dekan")} bantuan="Terisi otomatis saat diajukan.">
            {(id, d) => <Isian id={id} aria-describedby={d} disabled value={penyetuju?.dekan?.nama ?? "Belum diatur"} />}
          </Kolom>
        </div>
      </Kartu>

      <Kartu judul="Isi TOR">
        <div className="space-y-4">
          {[
            { k: "pendahuluan", label: "Pendahuluan / latar belakang", v: pendahuluan, s: setPendahuluan },
            { k: "tujuan", label: "Tujuan", v: tujuan, s: setTujuan },
            { k: "bentuk_kegiatan", label: "Bentuk kegiatan", v: bentuk, s: setBentuk },
            { k: "penutup", label: "Penutup", v: penutup, s: setPenutup },
          ].map((x) => (
            <Kolom key={x.k} label={x.label} wajib galat={g(x.k)} bantuan="Wajib diisi sebelum TOR diajukan.">
              {(id, d) => <EditorTeksKaya id={id} describedBy={d} nilai={x.v} ubah={x.s} salah={!!g(x.k)} />}
            </Kolom>
          ))}
        </div>
      </Kartu>

      <Kartu
        judul="Susunan panitia"
        aksi={
          <Tombol type="button" varian="kedua" ukuran="kecil" onClick={() => setPanitia((p) => [...p, { kunci: kunciBaru(), posisi_id: posisiAktif.find((x) => !x.sistem)?.id ?? "", pegawai: null }])}>
            <Plus className="size-3.5" aria-hidden /> Tambah panitia
          </Tombol>
        }
      >
        {g("panitia") && <div className="mb-3"><Pesan>{g("panitia")}</Pesan></div>}
        <p className="mb-3 text-xs text-slate-500">Wajib ada tepat satu Ketua, dan pengaju harus tercantum. Angka di kanan nama = kegiatan aktif / batas.</p>
        <ul className="space-y-2">
          {panitia.map((p, i) => (
            <li key={p.kunci} className="grid gap-2 sm:grid-cols-[13rem_1fr_auto]">
              <Pilihan
                aria-label={`Posisi panitia baris ${i + 1}`}
                salah={!!g(`panitia.${i}.posisi_id`)}
                value={p.posisi_id}
                onChange={(e) => setPanitia((xs) => xs.map((x) => (x.kunci === p.kunci ? { ...x, posisi_id: e.target.value } : x)))}
              >
                <option value="">— Posisi —</option>
                {posisiAktif.map((x) => <option key={x.id} value={x.id}>{x.nama}</option>)}
              </Pilihan>
              <PilihPegawai
                id={`panitia-${p.kunci}`}
                nilai={p.pegawai}
                salah={!!g(`panitia.${i}.user_id`)}
                ubah={(peg) => setPanitia((xs) => xs.map((x) => (x.kunci === p.kunci ? { ...x, pegawai: peg } : x)))}
              />
              <Tombol type="button" varian="hantu" aria-label={`Hapus panitia baris ${i + 1}`} onClick={() => setPanitia((xs) => xs.filter((x) => x.kunci !== p.kunci))}>
                <Trash2 className="size-4" />
              </Tombol>
            </li>
          ))}
        </ul>
      </Kartu>

      <Kartu
        judul="Jadwal kegiatan (rundown)"
        aksi={
          <Tombol type="button" varian="kedua" ukuran="kecil" onClick={() => setRundown((r) => [...r, { kunci: kunciBaru(), tanggal: r.at(-1)?.tanggal || mulai, jam: "", kegiatan: "", keterangan: "" }])}>
            <Plus className="size-3.5" aria-hidden /> Tambah baris
          </Tombol>
        }
      >
        {g("rundown") && <div className="mb-3"><Pesan>{g("rundown")}</Pesan></div>}
        <ul className="space-y-2">
          {rundown.map((r, i) => (
            <li key={r.kunci} className="grid gap-2 sm:grid-cols-[9.5rem_6.5rem_1fr_1fr_auto]">
              <Isian type="date" aria-label={`Tanggal baris ${i + 1}`} value={r.tanggal} onChange={(e) => setRundown((xs) => xs.map((x) => (x.kunci === r.kunci ? { ...x, tanggal: e.target.value } : x)))} />
              <Isian type="time" aria-label={`Jam baris ${i + 1}`} salah={!!g(`rundown.${i}.jam`)} value={r.jam} onChange={(e) => setRundown((xs) => xs.map((x) => (x.kunci === r.kunci ? { ...x, jam: e.target.value } : x)))} />
              <Isian aria-label={`Kegiatan baris ${i + 1}`} placeholder="Kegiatan" salah={!!g(`rundown.${i}.kegiatan`)} value={r.kegiatan} onChange={(e) => setRundown((xs) => xs.map((x) => (x.kunci === r.kunci ? { ...x, kegiatan: e.target.value } : x)))} />
              <Isian aria-label={`Keterangan baris ${i + 1}`} placeholder="Keterangan (opsional)" value={r.keterangan} onChange={(e) => setRundown((xs) => xs.map((x) => (x.kunci === r.kunci ? { ...x, keterangan: e.target.value } : x)))} />
              <Tombol type="button" varian="hantu" aria-label={`Hapus baris rundown ${i + 1}`} onClick={() => setRundown((xs) => xs.filter((x) => x.kunci !== r.kunci))}>
                <Trash2 className="size-4" />
              </Tombol>
            </li>
          ))}
        </ul>
      </Kartu>

      <Kartu
        judul="Rencana anggaran biaya (RAB)"
        aksi={
          <Tombol type="button" varian="kedua" ukuran="kecil" onClick={() => setAnggaran((a) => [...a, { kunci: kunciBaru(), komponen: "", volume: "", harga_satuan: 0, jumlah: 0 }])}>
            <Plus className="size-3.5" aria-hidden /> Tambah komponen
          </Tombol>
        }
      >
        {g("anggaran") && <div className="mb-3"><Pesan>{g("anggaran")}</Pesan></div>}
        <div className="mb-1 hidden gap-2 text-xs font-medium text-slate-500 sm:grid sm:grid-cols-[1fr_9rem_9rem_9rem_auto]">
          <span>Komponen</span><span>Volume</span><span className="text-right">Harga satuan (Rp)</span><span className="text-right">Jumlah (Rp)</span><span className="w-9" />
        </div>
        <ul className="space-y-2">
          {anggaran.map((a, i) => (
            <li key={a.kunci} className="grid gap-2 sm:grid-cols-[1fr_9rem_9rem_9rem_auto]">
              <Isian aria-label={`Komponen baris ${i + 1}`} placeholder="Komponen" salah={!!g(`anggaran.${i}.komponen`)} value={a.komponen} onChange={(e) => setAnggaran((xs) => xs.map((x) => (x.kunci === a.kunci ? { ...x, komponen: e.target.value } : x)))} />
              <Isian aria-label={`Volume baris ${i + 1}`} placeholder="mis. 30 orang" value={a.volume} onChange={(e) => setAnggaran((xs) => xs.map((x) => (x.kunci === a.kunci ? { ...x, volume: e.target.value } : x)))} />
              <IsianRupiah id={`harga-${a.kunci}`} label={`Harga satuan baris ${i + 1}`} nilai={a.harga_satuan} ubah={(n) => setAnggaran((xs) => xs.map((x) => (x.kunci === a.kunci ? { ...x, harga_satuan: n } : x)))} />
              <IsianRupiah id={`jumlah-${a.kunci}`} label={`Jumlah baris ${i + 1}`} nilai={a.jumlah} ubah={(n) => setAnggaran((xs) => xs.map((x) => (x.kunci === a.kunci ? { ...x, jumlah: n } : x)))} />
              <Tombol type="button" varian="hantu" aria-label={`Hapus komponen baris ${i + 1}`} onClick={() => setAnggaran((xs) => xs.filter((x) => x.kunci !== a.kunci))}>
                <Trash2 className="size-4" />
              </Tombol>
            </li>
          ))}
        </ul>
        <div className="mt-3 flex justify-end border-t border-slate-100 pt-3 text-sm">
          <span className="text-slate-600">Total:&nbsp;</span>
          <span className="font-semibold">{rupiah(total)}</span>
        </div>
      </Kartu>

      <div className="sticky bottom-0 -mx-3 flex flex-wrap justify-end gap-2 border-t border-slate-200 bg-white/95 px-3 py-3 backdrop-blur sm:mx-0 sm:rounded-xl sm:border">
        <Tombol type="button" varian="kedua" onClick={() => router.back()}>Batal</Tombol>
        <Tombol type="submit" memuat={simpan}>{awal ? "Simpan perubahan" : "Simpan draf"}</Tombol>
      </div>
    </form>
  );
}
