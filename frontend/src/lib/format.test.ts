import { describe, expect, test } from "bun:test";
import { angkaDariTeks, hariTanggal, labelStatus, ribuan, tanggal } from "./format";

describe("format", () => {
  test("ribuan & angka", () => {
    expect(ribuan(2250000)).toBe("2.250.000");
    expect(ribuan(0)).toBe("0");
    expect(angkaDariTeks("Rp 1.250.000")).toBe(1250000);
    expect(angkaDariTeks("")).toBe(0);
  });
  test("tanggal Indonesia", () => {
    expect(tanggal("2026-12-10")).toBe("10 Desember 2026");
    expect(hariTanggal("2026-12-10")).toBe("Kamis, 10 Desember 2026");
  });
  test("label status memakai fase saat disetujui", () => {
    expect(labelStatus("disetujui", "perlu_laporan")).toBe("Perlu laporan");
    expect(labelStatus("revisi_tor", null)).toBe("Revisi TOR");
  });
});
