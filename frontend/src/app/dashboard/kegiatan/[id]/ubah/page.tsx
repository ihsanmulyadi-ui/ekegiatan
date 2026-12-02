"use client";

import { useParams } from "next/navigation";
import { FormKegiatan } from "@/components/form-kegiatan";
import { Judul, Memuat, Pesan } from "@/components/ui";
import { useData } from "@/lib/gunakan-data";
import type { KegiatanDetail } from "@/lib/types";

export default function UbahKegiatan() {
  const { id } = useParams<{ id: string }>();
  const { data, galat, memuat } = useData<KegiatanDetail>(`/api/kegiatan/${id}`);
  if (memuat) return <Memuat />;
  if (galat || !data) return <Pesan>{galat ?? "Kegiatan tidak ditemukan."}</Pesan>;
  if (!data.aksi.includes("ubah")) return <Pesan jenis="peringatan">TOR ini tidak bisa diubah pada status sekarang.</Pesan>;
  return (
    <>
      <Judul sub={data.status === "revisi_tor" ? "Perbaiki sesuai catatan revisi, simpan, lalu ajukan ulang." : undefined}>Ubah TOR</Judul>
      {data.revisi && (
        <div className="mb-4">
          <Pesan jenis="peringatan">
            <strong>Catatan revisi dari {data.revisi.oleh.nama}:</strong> {data.revisi.catatan}
          </Pesan>
        </div>
      )}
      <FormKegiatan awal={data} />
    </>
  );
}
