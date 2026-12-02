import { describe, expect, test } from "bun:test";
import { denganBasePath, urlApi, urlMasuk } from "./base-path";

describe("base-path", () => {
  test("menambah basePath sekali saja", () => {
    expect(denganBasePath("/dashboard", "/kegiatan")).toBe("/kegiatan/dashboard");
    expect(denganBasePath("dashboard", "/kegiatan")).toBe("/kegiatan/dashboard");
    expect(denganBasePath("/kegiatan/dashboard", "/kegiatan")).toBe("/kegiatan/dashboard");
    expect(denganBasePath("/dashboard", "")).toBe("/dashboard");
  });
  test("url api same-origin", () => {
    expect(urlApi("/api/kegiatan", "/kegiatan")).toBe("/kegiatan/api/kegiatan");
    expect(urlApi("api/health", "/kegiatan/")).toBe("/kegiatan/api/health");
  });
  test("url masuk menyertakan tujuan ber-basePath", () => {
    expect(urlMasuk("/kegiatan/dashboard/kegiatan?x=1", "")).toBe("/masuk?tujuan=%2Fkegiatan%2Fdashboard%2Fkegiatan%3Fx%3D1");
  });
});
