import type { NextConfig } from "next";

const basePath = process.env.NEXT_PUBLIC_BASE_PATH ?? "/kegiatan";
const backend = process.env.BACKEND_ORIGIN ?? "http://127.0.0.1:8085";
// Hanya untuk pengembangan lokal: server login tiruan (dev/inti-tiruan). Kosong di produksi.
const intiTiruan = process.env.INTI_TIRUAN_ORIGIN ?? "";

const nextConfig: NextConfig = {
  basePath,
  images: { unoptimized: true },
  poweredByHeader: false,
  async headers() {
    return [
      {
        source: "/:path*",
        headers: [
          { key: "X-Robots-Tag", value: "noindex, nofollow" },
          { key: "X-Content-Type-Options", value: "nosniff" },
          { key: "Referrer-Policy", value: "strict-origin-when-cross-origin" },
        ],
      },
    ];
  },
  async rewrites() {
    const aturan = [{ source: "/api/:path*", destination: `${backend}/api/:path*` }];
    if (intiTiruan) {
      aturan.push(
        { source: "/masuk", destination: `${intiTiruan}/masuk`, basePath: false } as never,
        // Tanpa portal fk-apps: "/" (tautan "Kembali ke Portal") dialihkan server tiruan ke dasbor modul.
        { source: "/", destination: `${intiTiruan}/`, basePath: false } as never,
        { source: "/api/inti/:path*", destination: `${intiTiruan}/api/inti/:path*`, basePath: false } as never,
      );
    }
    return aturan;
  },
};

export default nextConfig;
