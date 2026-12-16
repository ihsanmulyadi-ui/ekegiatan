/**
 * Server login TIRUAN fk-apps — hanya untuk pengembangan lokal & CI.
 *
 * - Membangkitkan kunci Ed25519 baru setiap start, menyajikan JWKS.
 * - /masuk: memilih akun contoh dari inti.pengguna_publik lalu memasang cookie `fkapps_akses`
 *   (JWT EdDSA, klaim persis kontrak fk-apps §3) dan cookie sesi `fkapps_sesi`.
 * - /api/inti/auth/segarkan & /api/inti/auth/keluar.
 *
 * Variabel lingkungan:
 *   INTI_DATABASE_URL  (bawaan postgres://inti_tiruan:dev_inti_sandi@127.0.0.1:5432/kegiatan_dev)
 *   INTI_PORT          (bawaan 8090)
 *   INTI_HOST          (bawaan 127.0.0.1; 0.0.0.0 di dalam Docker demo)
 *   INTI_ISSUER        (bawaan https://fk-apps.unisba.ac.id)
 *   INTI_TUJUAN_AWAL   (bawaan /kegiatan/dashboard)
 *   INTI_TTL_DETIK     (bawaan 900)
 */
import { SQL } from "bun";

const DB_URL =
  process.env.INTI_DATABASE_URL ??
  "postgres://inti_tiruan:dev_inti_sandi@127.0.0.1:5432/kegiatan_dev";
const PORT = Number(process.env.INTI_PORT ?? 8090);
const HOST = process.env.INTI_HOST ?? "127.0.0.1";
const ISSUER = process.env.INTI_ISSUER ?? "https://fk-apps.unisba.ac.id";
const TUJUAN_AWAL = process.env.INTI_TUJUAN_AWAL ?? "/kegiatan/dashboard";
const TTL = Number(process.env.INTI_TTL_DETIK ?? 900);

const sql = new SQL(DB_URL);

// ---------- Kunci ----------
const pasangan = (await crypto.subtle.generateKey({ name: "Ed25519" }, true, [
  "sign",
  "verify",
])) as CryptoKeyPair;
const jwkPublik = await crypto.subtle.exportKey("jwk", pasangan.publicKey);
const KID = `tiruan-${crypto.randomUUID().slice(0, 8)}`;

const b64url = (data: Uint8Array | string) =>
  Buffer.from(typeof data === "string" ? new TextEncoder().encode(data) : data)
    .toString("base64")
    .replace(/\+/g, "-")
    .replace(/\//g, "_")
    .replace(/=+$/, "");

async function tandatangani(klaim: Record<string, unknown>): Promise<string> {
  const header = b64url(JSON.stringify({ alg: "EdDSA", typ: "JWT", kid: KID }));
  const isi = b64url(JSON.stringify(klaim));
  const masukan = `${header}.${isi}`;
  const ttd = new Uint8Array(
    await crypto.subtle.sign("Ed25519", pasangan.privateKey, new TextEncoder().encode(masukan)),
  );
  return `${masukan}.${b64url(ttd)}`;
}

// ---------- Sesi (memori) ----------
const sesi = new Map<string, string>(); // sid -> user id

async function buatToken(userId: string, sid: string): Promise<string | null> {
  const [u] = await sql`SELECT id, nik, username, nama, is_active FROM inti.pengguna_publik WHERE id = ${userId}`;
  if (!u || !u.is_active) return null;
  const izin = (await sql`SELECT izin FROM inti.izin_pengguna WHERE user_id = ${userId} ORDER BY izin`).map(
    (r: { izin: string }) => r.izin,
  );
  const peran = (await sql`SELECT peran FROM inti.peran_pengguna WHERE user_id = ${userId} ORDER BY peran`).map(
    (r: { peran: string }) => r.peran,
  );
  const jab = (await sql`SELECT kode FROM inti.jabatan_pengguna WHERE user_id = ${userId} ORDER BY urutan`).map(
    (r: { kode: string }) => r.kode,
  );
  const kini = Math.floor(Date.now() / 1000);
  return tandatangani({
    iss: ISSUER,
    sub: u.id,
    nik: u.nik ?? "",
    usr: u.username,
    nama: u.nama,
    peran,
    jab,
    izin,
    sid,
    iat: kini,
    exp: kini + TTL,
  });
}

function bacaCookie(req: Request, nama: string): string | null {
  const h = req.headers.get("cookie") ?? "";
  for (const bagian of h.split(";")) {
    const [k, ...v] = bagian.trim().split("=");
    if (k === nama) return v.join("=");
  }
  return null;
}

const cookieAkses = (token: string) =>
  `fkapps_akses=${token}; HttpOnly; SameSite=Lax; Path=/; Max-Age=${TTL}`;
const cookieSesi = (sid: string) =>
  `fkapps_sesi=${sid}; HttpOnly; SameSite=Lax; Path=/; Max-Age=${8 * 3600}`;
const hapusCookie = (nama: string) => `${nama}=; HttpOnly; SameSite=Lax; Path=/; Max-Age=0`;

function tujuanAman(t: string | null): string {
  if (!t || !t.startsWith("/") || t.startsWith("//")) return TUJUAN_AWAL;
  return t;
}

const esc = (s: unknown) =>
  String(s ?? "").replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[c]!);

async function halamanMasuk(tujuan: string): Promise<Response> {
  const akun = await sql`
    SELECT u.id, u.username, u.nama, u.nik,
           COALESCE(string_agg(DISTINCT pp.peran, ', '), '') AS peran,
           COALESCE((SELECT string_agg(j.nama, ', ' ORDER BY j.urutan) FROM inti.jabatan_pengguna j WHERE j.user_id = u.id), '') AS jabatan
    FROM inti.pengguna_publik u
    LEFT JOIN inti.peran_pengguna pp ON pp.user_id = u.id
    WHERE u.is_active
    GROUP BY u.id, u.username, u.nama, u.nik
    ORDER BY u.username`;
  const baris = akun
    .map(
      (a: Record<string, string>) => `
      <form method="post" action="/masuk">
        <input type="hidden" name="user_id" value="${esc(a.id)}">
        <input type="hidden" name="tujuan" value="${esc(tujuan)}">
        <button type="submit" data-username="${esc(a.username)}">
          <strong>${esc(a.nama)}</strong>
          <span>${esc(a.username)}${a.nik ? " · " + esc(a.nik) : ""}</span>
          <small>${esc(a.jabatan || "—")} · peran: ${esc(a.peran || "—")}</small>
        </button>
      </form>`,
    )
    .join("");
  const html = `<!doctype html><html lang="id"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Masuk (tiruan) — fk-apps</title>
<style>
 body{font-family:system-ui,sans-serif;background:#f4f6f8;margin:0;padding:24px;color:#1c252e}
 main{max-width:640px;margin:0 auto}
 h1{font-size:20px;margin:0 0 4px} p{color:#637381;margin:0 0 16px;font-size:14px}
 .peringatan{background:#fff5cc;border:1px solid #ffd666;padding:8px 12px;border-radius:8px;font-size:13px;margin-bottom:16px}
 form{margin:0 0 8px}
 button{width:100%;text-align:left;background:#fff;border:1px solid #dfe3e8;border-radius:10px;padding:12px 14px;cursor:pointer;display:grid;gap:2px;font:inherit}
 button:hover,button:focus-visible{border-color:#00a76f;outline:2px solid #00a76f33}
 span{font-size:13px;color:#454f5b} small{font-size:12px;color:#919eab}
</style></head><body><main>
<h1>Masuk ke fk-apps (TIRUAN)</h1>
<p>Server pengembangan. Pilih akun contoh (data fiktif).</p>
<div class="peringatan">Halaman ini hanya ada di lingkungan pengembangan. Di produksi, login ditangani Portal fk-apps.</div>
${baris}
</main></body></html>`;
  return new Response(html, { headers: { "content-type": "text/html; charset=utf-8" } });
}

const server = Bun.serve({
  port: PORT,
  hostname: HOST,
  async fetch(req) {
    const url = new URL(req.url);
    try {
      if (url.pathname === "/api/inti/.well-known/jwks.json") {
        return Response.json({ keys: [{ ...jwkPublik, kid: KID, alg: "EdDSA", use: "sig" }] });
      }
      if (url.pathname === "/masuk" && req.method === "GET") {
        return halamanMasuk(tujuanAman(url.searchParams.get("tujuan")));
      }
      if (url.pathname === "/masuk" && req.method === "POST") {
        const form = await req.formData();
        const userId = String(form.get("user_id") ?? "");
        const sid = crypto.randomUUID();
        const token = await buatToken(userId, sid);
        if (!token) return new Response("Akun tidak ditemukan", { status: 400 });
        sesi.set(sid, userId);
        const h = new Headers({ location: tujuanAman(String(form.get("tujuan") ?? "")) });
        h.append("set-cookie", cookieAkses(token));
        h.append("set-cookie", cookieSesi(sid));
        return new Response(null, { status: 303, headers: h });
      }
      if (url.pathname === "/api/inti/auth/segarkan" && req.method === "POST") {
        const sid = bacaCookie(req, "fkapps_sesi");
        const uid = sid ? sesi.get(sid) : undefined;
        if (!sid || !uid) return Response.json({ error: "Sesi berakhir" }, { status: 401 });
        const token = await buatToken(uid, sid);
        if (!token) return Response.json({ error: "Akun nonaktif" }, { status: 401 });
        return new Response(null, { status: 204, headers: { "set-cookie": cookieAkses(token) } });
      }
      if (url.pathname === "/api/inti/auth/keluar" && req.method === "POST") {
        const sid = bacaCookie(req, "fkapps_sesi");
        if (sid) sesi.delete(sid);
        const h = new Headers();
        h.append("set-cookie", hapusCookie("fkapps_akses"));
        h.append("set-cookie", hapusCookie("fkapps_sesi"));
        return new Response(null, { status: 204, headers: h });
      }
      // Uji/CI: terbitkan token untuk username tertentu (hanya server tiruan).
      if (url.pathname === "/api/inti/dev/token" && req.method === "GET") {
        const [u] = await sql`SELECT id FROM inti.pengguna_publik WHERE username = ${url.searchParams.get("username") ?? ""}`;
        if (!u) return Response.json({ error: "tidak ada" }, { status: 404 });
        const token = await buatToken(u.id, crypto.randomUUID());
        return Response.json({ token });
      }
      if (url.pathname === "/" || url.pathname === "") {
        return Response.redirect(TUJUAN_AWAL, 302);
      }
      return Response.json({ error: "Tidak ditemukan" }, { status: 404 });
    } catch (e) {
      console.error(e);
      return Response.json({ error: "Galat server tiruan" }, { status: 500 });
    }
  },
});

console.log(`inti tiruan: http://${server.hostname}:${server.port} (kid ${KID})`);
