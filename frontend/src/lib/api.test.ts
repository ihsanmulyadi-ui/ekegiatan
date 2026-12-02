import { describe, expect, test } from "bun:test";
import { buatKlien, GalatApi } from "./api";

function respon(status: number, body?: unknown) {
  return new Response(body === undefined ? null : JSON.stringify(body), { status });
}

describe("klien api", () => {
  test("401 → segarkan sekali → ulangi permintaan", async () => {
    const log: string[] = [];
    let percobaan = 0;
    const klien = buatKlien({
      fetch: async (url, init) => {
        log.push(`${init?.method ?? "GET"} ${url}`);
        if (url.endsWith("/api/inti/auth/segarkan")) return respon(204);
        percobaan++;
        return percobaan === 1 ? respon(401, { error: "x" }) : respon(200, { ok: true });
      },
      alihkan: () => {
        throw new Error("tidak boleh dialihkan");
      },
      lokasiSekarang: () => "/kegiatan/dashboard",
    });
    const hasil = await klien.get<{ ok: boolean }>("/api/auth/me");
    expect(hasil.ok).toBe(true);
    expect(log).toEqual(["GET /kegiatan/api/auth/me", "POST /api/inti/auth/segarkan", "GET /kegiatan/api/auth/me"]);
  });

  test("masih 401 setelah segarkan → ke /masuk dengan tujuan", async () => {
    let tujuan = "";
    const klien = buatKlien({
      fetch: async (url) => (url.endsWith("/segarkan") ? respon(401) : respon(401)),
      alihkan: (u) => {
        tujuan = u;
      },
      lokasiSekarang: () => "/kegiatan/dashboard/kegiatan",
    });
    await expect(klien.get("/api/kegiatan")).rejects.toBeInstanceOf(GalatApi);
    expect(tujuan).toBe("/masuk?tujuan=%2Fkegiatan%2Fdashboard%2Fkegiatan");
  });

  test("galat JSON backend diteruskan beserta kode & details", async () => {
    const klien = buatKlien({
      fetch: async () => respon(422, { error: "Periksa kembali isian Anda.", kode: "VALIDASI", details: { nama: "Wajib diisi." } }),
      alihkan: () => {},
      lokasiSekarang: () => "/",
    });
    try {
      await klien.post("/api/kegiatan", {});
      throw new Error("harus gagal");
    } catch (e) {
      const g = e as GalatApi;
      expect(g.status).toBe(422);
      expect(g.kode).toBe("VALIDASI");
      expect(g.details?.nama).toBe("Wajib diisi.");
    }
  });

  test("selalu credentials same-origin", async () => {
    let cred: RequestCredentials | undefined;
    const klien = buatKlien({
      fetch: async (_u, init) => {
        cred = init?.credentials;
        return respon(200, {});
      },
      alihkan: () => {},
      lokasiSekarang: () => "/",
    });
    await klien.get("/api/health");
    expect(cred).toBe("same-origin");
  });
});
