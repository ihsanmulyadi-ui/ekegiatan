import { describe, expect, test } from "bun:test";
import { adaBawah, persetujuanBerlaku } from "./alur";
import type { Riwayat } from "./types";

const r = (tingkat: number | null, keputusan: Riwayat["keputusan"], kembali_ke: Riwayat["kembali_ke"] = null, waktu = "w"): Riwayat => ({
  id: Math.random().toString(),
  tahap: "tor",
  tingkat,
  keputusan,
  catatan: "",
  kembali_ke,
  oleh: { id: "x", nama: "x" },
  waktu,
});

describe("alur persetujuan (sama dengan backend)", () => {
  test("revisi 'saya' mempertahankan persetujuan di bawahnya", () => {
    const m = persetujuanBerlaku([r(3, "setujui", null, "a"), r(2, "setujui", null, "b"), r(1, "revisi", "saya")], "tor");
    expect([...m.keys()].sort()).toEqual([2, 3]);
  });
  test("revisi 'bawah' menghapus semua di bawahnya", () => {
    const m = persetujuanBerlaku([r(3, "setujui"), r(2, "setujui"), r(1, "revisi", "bawah")], "tor");
    expect(m.size).toBe(0);
  });
  test("ada pejabat di bawah", () => {
    expect(adaBawah(2, [3, 2, 1])).toBe(true);
    expect(adaBawah(2, [2, 1])).toBe(false);
  });
});
