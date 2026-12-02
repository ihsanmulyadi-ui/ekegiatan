//! Teks kaya: disanitasi dengan daftar putih sebelum disimpan, lalu diurai menjadi
//! blok sederhana untuk PDF (tidak pernah dievaluasi sebagai markup).

use serde::Serialize;
use std::collections::HashSet;

pub const MAKS_TEKS_KAYA: usize = 20_000;
const TAG_DIIZINKAN: [&str; 10] = ["p", "br", "strong", "b", "em", "i", "u", "ol", "ul", "li"];

/// Sanitasi HTML: hanya tag daftar putih, semua atribut dibuang.
pub fn sanitasi(html: &str) -> String {
    let tags: HashSet<&str> = TAG_DIIZINKAN.iter().copied().collect();
    ammonia::Builder::empty()
        .tags(tags)
        .link_rel(None)
        .clean(html)
        .to_string()
        .trim()
        .to_string()
}

/// Apakah teks kaya kosong setelah tag dibuang.
pub fn kosong(html: &str) -> bool {
    teks_polos(html).trim().is_empty()
}

pub fn teks_polos(html: &str) -> String {
    let mut out = String::new();
    let mut dalam_tag = false;
    for c in html.chars() {
        match c {
            '<' => dalam_tag = true,
            '>' => {
                dalam_tag = false;
                out.push(' ');
            }
            _ if !dalam_tag => out.push(c),
            _ => {}
        }
    }
    dekode_entitas(&out)
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Potongan {
    pub x: String,
    pub b: bool,
    pub i: bool,
    pub u: bool,
    pub br: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(tag = "t")]
pub enum Blok {
    #[serde(rename = "p")]
    Paragraf { isi: Vec<Potongan> },
    #[serde(rename = "ol")]
    Bernomor { butir: Vec<Vec<Potongan>> },
    #[serde(rename = "ul")]
    Berpoin { butir: Vec<Vec<Potongan>> },
}

fn dekode_entitas(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut sisa = s;
    while let Some(pos) = sisa.find('&') {
        out.push_str(&sisa[..pos]);
        let ekor = &sisa[pos..];
        if let Some(akhir) = ekor.find(';').filter(|&a| a <= 10) {
            let ent = &ekor[1..akhir];
            let ganti = match ent {
                "amp" => Some('&'),
                "lt" => Some('<'),
                "gt" => Some('>'),
                "quot" => Some('"'),
                "apos" => Some('\''),
                "nbsp" => Some('\u{a0}'),
                _ => ent
                    .strip_prefix("#x")
                    .and_then(|h| u32::from_str_radix(h, 16).ok())
                    .or_else(|| ent.strip_prefix('#').and_then(|d| d.parse().ok()))
                    .and_then(char::from_u32),
            };
            if let Some(c) = ganti {
                out.push(c);
                sisa = &ekor[akhir + 1..];
                continue;
            }
        }
        out.push('&');
        sisa = &ekor[1..];
    }
    out.push_str(sisa);
    out
}

/// Urai HTML yang SUDAH disanitasi menjadi blok.
pub fn ke_blok(html: &str) -> Vec<Blok> {
    let mut blok: Vec<Blok> = Vec::new();
    let mut paragraf: Vec<Potongan> = Vec::new();
    let mut daftar: Option<(bool, Vec<Vec<Potongan>>)> = None; // (bernomor, butir)
    let mut butir: Option<Vec<Potongan>> = None;
    let (mut b, mut i, mut u) = (0u32, 0u32, 0u32);

    let dorong_teks = |teks: &str,
                       b: u32,
                       i: u32,
                       u: u32,
                       paragraf: &mut Vec<Potongan>,
                       butir: &mut Option<Vec<Potongan>>| {
        let x = dekode_entitas(teks);
        if x.is_empty() {
            return;
        }
        let p = Potongan {
            x,
            b: b > 0,
            i: i > 0,
            u: u > 0,
            br: false,
        };
        match butir {
            Some(v) => v.push(p),
            None => paragraf.push(p),
        }
    };

    fn tutup_paragraf(blok: &mut Vec<Blok>, paragraf: &mut Vec<Potongan>) {
        let bermakna = paragraf.iter().any(|p| p.br || !p.x.trim().is_empty());
        if bermakna {
            blok.push(Blok::Paragraf {
                isi: std::mem::take(paragraf),
            });
        } else {
            paragraf.clear();
        }
    }

    let mut sisa = html;
    while !sisa.is_empty() {
        if let Some(awal) = sisa.find('<') {
            if awal > 0 {
                dorong_teks(&sisa[..awal], b, i, u, &mut paragraf, &mut butir);
            }
            let ekor = &sisa[awal..];
            let Some(akhir) = ekor.find('>') else {
                dorong_teks(ekor, b, i, u, &mut paragraf, &mut butir);
                break;
            };
            let tag = ekor[1..akhir]
                .trim()
                .trim_end_matches('/')
                .trim()
                .to_ascii_lowercase();
            sisa = &ekor[akhir + 1..];
            match tag.as_str() {
                "p" => tutup_paragraf(&mut blok, &mut paragraf),
                "/p" => tutup_paragraf(&mut blok, &mut paragraf),
                "br" => {
                    let p = Potongan {
                        x: String::new(),
                        b: false,
                        i: false,
                        u: false,
                        br: true,
                    };
                    match &mut butir {
                        Some(v) => v.push(p),
                        None => paragraf.push(p),
                    }
                }
                "strong" | "b" => b += 1,
                "/strong" | "/b" => b = b.saturating_sub(1),
                "em" | "i" => i += 1,
                "/em" | "/i" => i = i.saturating_sub(1),
                "u" => u += 1,
                "/u" => u = u.saturating_sub(1),
                "ol" | "ul" => {
                    tutup_paragraf(&mut blok, &mut paragraf);
                    if daftar.is_none() {
                        daftar = Some((tag == "ol", Vec::new()));
                    }
                }
                "li" => {
                    if let (Some(v), Some((_, d))) = (butir.take(), daftar.as_mut()) {
                        if !v.is_empty() {
                            d.push(v);
                        }
                    }
                    butir = Some(Vec::new());
                }
                "/li" => {
                    if let (Some(v), Some((_, d))) = (butir.take(), daftar.as_mut()) {
                        if !v.is_empty() {
                            d.push(v);
                        }
                    }
                }
                "/ol" | "/ul" => {
                    if let Some(v) = butir.take() {
                        if let Some((_, d)) = daftar.as_mut() {
                            if !v.is_empty() {
                                d.push(v);
                            }
                        }
                    }
                    if let Some((bernomor, d)) = daftar.take() {
                        if !d.is_empty() {
                            blok.push(if bernomor {
                                Blok::Bernomor { butir: d }
                            } else {
                                Blok::Berpoin { butir: d }
                            });
                        }
                    }
                }
                _ => {}
            }
        } else {
            dorong_teks(sisa, b, i, u, &mut paragraf, &mut butir);
            break;
        }
    }
    if let Some((bernomor, mut d)) = daftar.take() {
        if let Some(v) = butir.take() {
            if !v.is_empty() {
                d.push(v);
            }
        }
        if !d.is_empty() {
            blok.push(if bernomor {
                Blok::Bernomor { butir: d }
            } else {
                Blok::Berpoin { butir: d }
            });
        }
    }
    tutup_paragraf(&mut blok, &mut paragraf);
    blok
}

#[cfg(test)]
mod uji {
    use super::*;

    #[test]
    fn sanitasi_membuang_skrip_dan_atribut() {
        let kotor = r#"<p onclick="x()">Halo <script>alert(1)</script><a href="javascript:x">tautan</a> <strong style="c">tebal</strong></p><img src=x onerror=alert(1)>"#;
        let bersih = sanitasi(kotor);
        assert!(!bersih.contains("script"));
        assert!(!bersih.contains("onclick"));
        assert!(!bersih.contains("onerror"));
        assert!(!bersih.contains("href"));
        assert!(bersih.contains("<strong>tebal</strong>"));
    }

    #[test]
    fn kosong_setelah_tag_dibuang() {
        assert!(kosong("<p><br></p>"));
        assert!(!kosong("<p>isi</p>"));
    }

    #[test]
    fn urai_paragraf_dan_daftar() {
        let html = sanitasi("<p>Satu <strong>dua</strong> &amp; tiga</p><ol><li>A</li><li><em>B</em></li></ol><p>akhir</p>");
        let b = ke_blok(&html);
        assert_eq!(b.len(), 3);
        match &b[0] {
            Blok::Paragraf { isi } => {
                assert_eq!(isi.len(), 3);
                assert!(isi[1].b);
                assert_eq!(isi[2].x, " & tiga");
            }
            _ => panic!("harus paragraf"),
        }
        match &b[1] {
            Blok::Bernomor { butir } => {
                assert_eq!(butir.len(), 2);
                assert!(butir[1][0].i);
            }
            _ => panic!("harus daftar bernomor"),
        }
    }

    #[test]
    fn teks_tanpa_tag_jadi_paragraf() {
        let b = ke_blok("hanya teks");
        assert_eq!(b.len(), 1);
    }
}
