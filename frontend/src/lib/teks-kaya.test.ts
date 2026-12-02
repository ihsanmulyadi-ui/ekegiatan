import { describe, expect, test } from "bun:test";
import { bersihkanHtml, teksKosong, uraiHtml } from "./teks-kaya";

describe("teks kaya", () => {
  test("membuang tag & atribut di luar daftar putih", () => {
    const h = bersihkanHtml('<p onclick="x()">Halo <script>alert(1)</script><b>tebal</b> <a href="javascript:x">t</a></p><img src=x onerror=y>');
    expect(h).not.toContain("script>");
    expect(h).not.toContain("onclick");
    expect(h).not.toContain("onerror");
    expect(h).not.toContain("href");
    expect(h).toContain("<strong>tebal</strong>");
  });
  test("teks di-escape saat dibangun ulang", () => {
    expect(bersihkanHtml("<p>a &lt;b&gt; &amp; c</p>")).toBe("<p>a &lt;b&gt; &amp; c</p>");
  });
  test("daftar bernomor & berpoin", () => {
    const b = uraiHtml("<ol><li>Satu</li><li><em>Dua</em></li></ol><ul><li>x</li></ul>");
    expect(b.map((x) => x.t)).toEqual(["ol", "ul"]);
  });
  test("kosong", () => {
    expect(teksKosong("<p><br></p>")).toBe(true);
    expect(teksKosong("<p>isi</p>")).toBe(false);
  });
});
