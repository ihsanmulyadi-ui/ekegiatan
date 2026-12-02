"use client";

import { FormKegiatan } from "@/components/form-kegiatan";
import { Judul, Pesan } from "@/components/ui";
import { useAuth } from "@/lib/auth-context";

export default function KegiatanBaru() {
  const { punya } = useAuth();
  if (!punya("kegiatan:ajukan")) return <Pesan>Anda tidak memiliki izin mengajukan kegiatan.</Pesan>;
  return (
    <>
      <Judul sub="Isi TOR lalu simpan sebagai draf. Setelah lengkap, ajukan dari halaman detail.">Ajukan kegiatan baru</Judul>
      <FormKegiatan />
    </>
  );
}
