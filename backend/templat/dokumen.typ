// Templat TOR & Laporan eKegiatan FK Unisba.
// Semua isi berasal dari data.json dan diperlakukan sebagai teks/data, bukan markup.

#let d = json("data.json")
#let hijau = rgb("#00A76F")

#set document(title: d.judul_dokumen, author: "Fakultas Kedokteran Universitas Islam Bandung")
#set text(font: "Libertinus Serif", size: 12pt, lang: "id")
#set par(justify: true, leading: 0.7em, spacing: 0.9em)
#show table: set par(justify: false)
#set page(
  paper: "a4",
  margin: (top: 2.5cm, bottom: 2.5cm, left: 3cm, right: 2.5cm),
  footer: context {
    set text(size: 8pt, fill: luma(110))
    [#d.kode_dokumen #h(1fr) Halaman #counter(page).display() dari #counter(page).final().first()]
  },
)

// ---------- Teks kaya (blok dari backend) ----------
#let potongan(rs) = {
  for r in rs {
    if r.br {
      linebreak()
    } else {
      let c = [#r.x]
      if r.b { c = strong(c) }
      if r.i { c = emph(c) }
      if r.u { c = underline(c) }
      c
    }
  }
}

#let teks-kaya(bs) = {
  if bs.len() == 0 {
    text(fill: luma(120), style: "italic")[—]
  }
  for b in bs {
    if b.t == "p" {
      par(potongan(b.isi))
    } else if b.t == "ol" {
      enum(..b.butir.map(it => potongan(it)))
    } else {
      list(..b.butir.map(it => potongan(it)))
    }
  }
}

// ---------- Tanda tangan / pengesahan ----------
#let ttd(label, t) = block(breakable: false, width: 100%)[
  #set align(center)
  #set par(justify: false)
  #label \
  #t.jabatan
  #v(0.3cm)
  #if t.status != "" {
    box(stroke: 0.6pt + hijau, inset: (x: 6pt, y: 4pt), radius: 2pt,
      text(size: 7.5pt, fill: hijau)[#t.status])
  } else {
    v(1.1cm)
  }
  #v(0.3cm)
  #text(weight: "bold")[#underline(t.nama)] \
  #if t.nik != "" [NIK. #t.nik]
]

// =====================================================================
// HALAMAN 1 — SAMPUL
// =====================================================================
#page(footer: none)[
  #set align(center)
  #set par(justify: false)
  #set text(size: 14pt, weight: "bold")
  #v(0.5cm)
  #d.judul_sampul.at(0) \
  #text(style: "italic")[#d.judul_sampul.at(1)]
  #v(0.8cm)
  #upper(d.nama)
  #v(1fr)
  #image("logo.png", height: 6.5cm)
  #v(1fr)
  #text(style: "italic")[Person In Charge] #text[(PIC):]
  #v(0.2cm)
  #d.pic.nama
  #v(1fr)
  FAKULTAS KEDOKTERAN \
  UNIVERSITAS ISLAM BANDUNG \
  #d.tahun_ajaran
  #v(0.5cm)
]

// =====================================================================
// HALAMAN 2 — LEMBAR PENGESAHAN
// =====================================================================
#page[
  #align(center, text(size: 14pt, weight: "bold")[LEMBAR PENGESAHAN])
  #v(0.8cm)
  #table(
    columns: (4.6cm, 0.4cm, 1fr),
    stroke: none,
    inset: (x: 0pt, y: 4pt),
    [Nama Kegiatan], [:], [#d.nama],
    [Nama/PIC], [:], [#d.pic.nama],
    [NIK], [:], [#d.pic.nik],
    [Jabatan], [:], [#d.pic.jabatan],
    [Waktu Pelaksanaan], [:], [#d.waktu.hari_tanggal],
    [Tempat], [:], [#d.waktu.tempat],
  )
  #v(0.9cm)
  #let p = d.pengesahan
  #if p.kaunit != none {
    align(center)[Bandung, #d.tanggal_kota]
    v(0.2cm)
    grid(columns: (1fr, 1fr), column-gutter: 1cm, [], ttd([], p.pic))
    v(0.7cm)
    grid(columns: (1fr, 1fr), column-gutter: 1cm,
      ttd([Mengetahui,], p.wadek), ttd([Mengetahui,], p.kaunit))
  } else {
    grid(columns: (1fr, 1fr), column-gutter: 1cm,
      ttd([Mengetahui,], p.wadek),
      ttd([Bandung, #d.tanggal_kota], p.pic))
  }
  #v(0.7cm)
  #ttd([Menyetujui,], p.dekan)
  #v(1fr)
  #set text(size: 8pt, fill: luma(110))
  #set par(justify: false)
  Persetujuan pada dokumen ini diberikan secara elektronik melalui aplikasi eKegiatan fk-apps FK Unisba.
  Stempel hijau menunjukkan pejabat yang telah menyetujui beserta waktunya.
]

// =====================================================================
// HALAMAN ISI
// =====================================================================
#grid(
  columns: (1.6cm, 1fr),
  column-gutter: 0.4cm,
  align: (center + horizon, left + horizon),
  image("logo.png", height: 1.5cm),
  [#set par(justify: false)
   #text(weight: "bold", size: 11pt)[FAKULTAS KEDOKTERAN \ UNIVERSITAS ISLAM BANDUNG]],
)
#line(length: 100%, stroke: 1.5pt)
#v(0.3cm)
#align(center)[
  #set par(justify: false)
  #text(weight: "bold")[#d.judul_isi.at(0)] \
  #if d.judul_isi.at(1) != "" [(#text(weight: "bold", style: "italic")[#d.judul_isi.at(1)])]
  #v(0.2cm)
  #block(width: 11cm, text(weight: "bold")[#upper(d.nama)])
]
#line(length: 100%, stroke: 2pt)
#v(0.2cm)

#let bagian(n, judul) = block(above: 1.3em, below: 0.7em, sticky: true,
  text(weight: "bold")[#n. #judul])

#let tabel-garis = (x, y) => 0.5pt + black

#let waktu-tempat = [
  Kegiatan ini #d.waktu.kata_kerja pada:
  #table(
    columns: (0.7cm, 3.2cm, 0.4cm, 1fr),
    stroke: none,
    inset: (x: 0pt, y: 3pt),
    [a.], [Hari/tanggal], [:], [#d.waktu.hari_tanggal],
    [b.], [Waktu], [:], [#d.waktu.jam],
    [c.], [Tempat], [:], [#d.waktu.tempat],
  )
]

#let jadwal = table(
  columns: (2.6cm, 1.8cm, 1fr, 1fr),
  stroke: tabel-garis,
  inset: 5pt,
  align: (left, center, left, left),
  table.header(
    ..([Tanggal], [Waktu], [Kegiatan], [Keterangan]).map(x => align(center, strong(x))),
  ),
  ..d.rundown.map(r => ([#r.tanggal], [#r.jam], [#r.kegiatan], [#r.keterangan])).flatten(),
)

#let susunan = table(
  columns: (1fr, 1fr),
  stroke: none,
  inset: (x: 0pt, y: 3pt),
  ..d.panitia.map(x => ([#x.posisi], stack(spacing: 0.5em, ..x.nama.map(n => [#n])))).flatten(),
)

#let rab = [
  #table(
    columns: (0.9cm, 1fr, 2.3cm, 2.9cm, 2.9cm),
    stroke: tabel-garis,
    inset: 5pt,
    align: (center, left, left, right, right),
    table.header(
      ..([No], [Komponen], [Vol], [Unit cost (Rp)], [Jumlah (Rp)]).map(x => align(center, strong(x))),
    ),
    ..d.anggaran.map(a => ([#a.no], [#a.komponen], [#a.volume], [#a.harga_satuan], [#a.jumlah])).flatten(),
    table.cell(colspan: 4, align: right, strong[TOTAL]), strong[#d.total],
  )
  #text(weight: "bold")[Terbilang:] #text(style: "italic")[#d.terbilang]
]

#let lampiran = if d.lampiran.len() == 0 {
  text(fill: luma(120), style: "italic")[Tidak ada lampiran.]
} else {
  enum(..d.lampiran.map(x => [#x]))
}

#let daftar = if d.jenis == "tor" {
  (
    ("PENDAHULUAN", teks-kaya(d.isi.pendahuluan)),
    ("TUJUAN", teks-kaya(d.isi.tujuan)),
    ("BENTUK KEGIATAN", teks-kaya(d.isi.bentuk_kegiatan)),
    ("WAKTU DAN TEMPAT KEGIATAN", waktu-tempat),
    ("JADWAL KEGIATAN", jadwal),
    ("SUSUNAN KEANGGOTAAN/KEPANITIAAN", susunan),
    ("RENCANA ANGGARAN BIAYA", rab),
    ("PENUTUP", teks-kaya(d.isi.penutup)),
    ("LAMPIRAN", lampiran),
  )
} else {
  (
    ("PENDAHULUAN", teks-kaya(d.isi.pendahuluan)),
    ("TUJUAN", teks-kaya(d.isi.tujuan)),
    ("BENTUK KEGIATAN", teks-kaya(d.isi.bentuk_kegiatan)),
    ("WAKTU DAN TEMPAT KEGIATAN", waktu-tempat),
    ("JADWAL KEGIATAN", jadwal),
    ("SUSUNAN KEANGGOTAAN/KEPANITIAAN", susunan),
    ("HASIL / CAPAIAN KEGIATAN", teks-kaya(d.laporan.capaian)),
    ("EVALUASI DAN TINDAK LANJUT", teks-kaya(d.laporan.evaluasi)),
    ("PENUTUP", teks-kaya(d.laporan.penutup_laporan)),
    ("LAMPIRAN", lampiran),
  )
}

#for (i, b) in daftar.enumerate() {
  bagian(i + 1, b.at(0))
  b.at(1)
}
