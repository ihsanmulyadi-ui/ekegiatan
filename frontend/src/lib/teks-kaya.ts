/**
 * Teks kaya (HTML yang sudah disanitasi backend) diurai menjadi blok sederhana,
 * lalu dirender sebagai elemen React — tanpa dangerouslySetInnerHTML.
 */
export interface Potongan {
  x: string;
  b: boolean;
  i: boolean;
  u: boolean;
  br: boolean;
}
export type Blok =
  | { t: "p"; isi: Potongan[] }
  | { t: "ol"; butir: Potongan[][] }
  | { t: "ul"; butir: Potongan[][] };

const ENTITAS: Record<string, string> = {
  amp: "&", lt: "<", gt: ">", quot: '"', apos: "'", nbsp: " ", "#39": "'",
};

export function dekodeEntitas(s: string): string {
  return s.replace(/&(#x[0-9a-f]+|#\d+|[a-z]+);/gi, (m, e: string) => {
    if (ENTITAS[e]) return ENTITAS[e];
    if (e.startsWith("#x") || e.startsWith("#X")) return String.fromCodePoint(parseInt(e.slice(2), 16));
    if (e.startsWith("#")) return String.fromCodePoint(parseInt(e.slice(1), 10));
    return m;
  });
}

export function escapeHtml(s: string): string {
  return s
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;");
}

export function uraiHtml(html: string): Blok[] {
  const blok: Blok[] = [];
  let paragraf: Potongan[] = [];
  let daftar: { ol: boolean; butir: Potongan[][] } | null = null;
  let butir: Potongan[] | null = null;
  let b = 0, i = 0, u = 0;

  const dorong = (p: Potongan) => (butir ? butir.push(p) : paragraf.push(p));
  const tutupParagraf = () => {
    if (paragraf.some((p) => p.br || p.x.trim())) blok.push({ t: "p", isi: paragraf });
    paragraf = [];
  };
  const tutupButir = () => {
    if (butir && daftar && butir.length) daftar.butir.push(butir);
    butir = null;
  };
  const tutupDaftar = () => {
    tutupButir();
    if (daftar && daftar.butir.length) blok.push({ t: daftar.ol ? "ol" : "ul", butir: daftar.butir });
    daftar = null;
  };

  const re = /<\s*(\/?)\s*([a-z0-9]+)[^>]*>|([^<]+)/gi;
  let m: RegExpExecArray | null;
  while ((m = re.exec(html))) {
    if (m[3] !== undefined) {
      const x = dekodeEntitas(m[3]);
      if (x) dorong({ x, b: b > 0, i: i > 0, u: u > 0, br: false });
      continue;
    }
    const tutup = m[1] === "/";
    const tag = m[2].toLowerCase();
    switch (tag) {
      case "p":
        tutupParagraf();
        break;
      case "br":
        dorong({ x: "", b: false, i: false, u: false, br: true });
        break;
      case "strong":
      case "b":
        b = tutup ? Math.max(0, b - 1) : b + 1;
        break;
      case "em":
      case "i":
        i = tutup ? Math.max(0, i - 1) : i + 1;
        break;
      case "u":
        u = tutup ? Math.max(0, u - 1) : u + 1;
        break;
      case "ol":
      case "ul":
        if (tutup) tutupDaftar();
        else {
          tutupParagraf();
          if (!daftar) daftar = { ol: tag === "ol", butir: [] };
        }
        break;
      case "li":
        tutupButir();
        if (!tutup) butir = [];
        break;
      default:
        break;
    }
  }
  tutupDaftar();
  tutupParagraf();
  return blok;
}

function potonganKeHtml(ps: Potongan[]): string {
  return ps
    .map((p) => {
      if (p.br) return "<br>";
      let s = escapeHtml(p.x);
      if (p.u) s = `<u>${s}</u>`;
      if (p.i) s = `<em>${s}</em>`;
      if (p.b) s = `<strong>${s}</strong>`;
      return s;
    })
    .join("");
}

/** Bangun ulang HTML bersih dari blok (dipakai untuk mengisi editor). */
export function blokKeHtml(bs: Blok[]): string {
  return bs
    .map((bl) => {
      if (bl.t === "p") return `<p>${potonganKeHtml(bl.isi)}</p>`;
      const tag = bl.t;
      return `<${tag}>${bl.butir.map((x) => `<li>${potonganKeHtml(x)}</li>`).join("")}</${tag}>`;
    })
    .join("");
}

/** Bersihkan HTML apa pun menjadi HTML daftar-putih (parse lalu bangun ulang). */
export function bersihkanHtml(html: string): string {
  return blokKeHtml(uraiHtml(html));
}

export function teksKosong(html: string): boolean {
  return uraiHtml(html).every((b) =>
    b.t === "p" ? b.isi.every((p) => !p.x.trim()) : b.butir.every((x) => x.every((p) => !p.x.trim())),
  );
}
