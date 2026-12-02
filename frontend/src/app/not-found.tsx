import Link from "next/link";

export default function TidakDitemukan() {
  return (
    <main className="mx-auto max-w-md px-4 py-24 text-center">
      <h1 className="text-xl font-semibold">Halaman tidak ditemukan</h1>
      <p className="mt-2 text-sm text-slate-500">Alamat yang Anda buka tidak ada di eKegiatan.</p>
      <Link href="/dashboard" className="mt-6 inline-block text-sm font-medium text-utama-700 underline">
        Kembali ke dasbor
      </Link>
    </main>
  );
}
