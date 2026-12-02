import type { Metadata } from "next";
import "./globals.css";

export const metadata: Metadata = {
  title: { default: "eKegiatan — FK Unisba", template: "%s · eKegiatan" },
  description: "Pengajuan TOR, persetujuan, SK, dan laporan kegiatan Fakultas Kedokteran Unisba",
  robots: { index: false, follow: false },
};

export default function RootLayout({ children }: Readonly<{ children: React.ReactNode }>) {
  return (
    <html lang="id">
      <body>{children}</body>
    </html>
  );
}
