//! Angka → kata Bahasa Indonesia ("terbilang").

const SATUAN: [&str; 12] = [
    "", "satu", "dua", "tiga", "empat", "lima", "enam", "tujuh", "delapan", "sembilan", "sepuluh",
    "sebelas",
];

fn bilang(n: u64) -> String {
    let n_us = n as usize;
    match n {
        0 => String::new(),
        1..=11 => SATUAN.get(n_us).copied().unwrap_or("").to_string(),
        12..=19 => format!("{} belas", bilang(n - 10)),
        20..=99 => gabung(format!("{} puluh", bilang(n / 10)), bilang(n % 10)),
        100..=199 => gabung("seratus".into(), bilang(n - 100)),
        200..=999 => gabung(format!("{} ratus", bilang(n / 100)), bilang(n % 100)),
        1_000..=1_999 => gabung("seribu".into(), bilang(n - 1_000)),
        2_000..=999_999 => gabung(format!("{} ribu", bilang(n / 1_000)), bilang(n % 1_000)),
        1_000_000..=999_999_999 => gabung(
            format!("{} juta", bilang(n / 1_000_000)),
            bilang(n % 1_000_000),
        ),
        1_000_000_000..=999_999_999_999 => gabung(
            format!("{} miliar", bilang(n / 1_000_000_000)),
            bilang(n % 1_000_000_000),
        ),
        _ => gabung(
            format!("{} triliun", bilang(n / 1_000_000_000_000)),
            bilang(n % 1_000_000_000_000),
        ),
    }
}

fn gabung(a: String, b: String) -> String {
    if b.is_empty() {
        a
    } else {
        format!("{a} {b}")
    }
}

/// Terbilang untuk rupiah, mis. 2250000 → "dua juta dua ratus lima puluh ribu rupiah".
pub fn rupiah(n: i64) -> String {
    let abs = n.unsigned_abs();
    let kata = if abs == 0 {
        "nol".to_string()
    } else {
        bilang(abs)
    };
    if n < 0 {
        format!("minus {kata} rupiah")
    } else {
        format!("{kata} rupiah")
    }
}

/// Format ribuan Indonesia: 2250000 → "2.250.000".
pub fn format_ribuan(n: i64) -> String {
    let s = n.unsigned_abs().to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push('.');
        }
        out.push(c);
    }
    if n < 0 {
        format!("-{out}")
    } else {
        out
    }
}

#[cfg(test)]
mod uji {
    use super::*;

    #[test]
    fn bilangan_dasar() {
        assert_eq!(rupiah(0), "nol rupiah");
        assert_eq!(rupiah(1), "satu rupiah");
        assert_eq!(rupiah(10), "sepuluh rupiah");
        assert_eq!(rupiah(11), "sebelas rupiah");
        assert_eq!(rupiah(12), "dua belas rupiah");
        assert_eq!(rupiah(19), "sembilan belas rupiah");
        assert_eq!(rupiah(20), "dua puluh rupiah");
        assert_eq!(rupiah(21), "dua puluh satu rupiah");
        assert_eq!(rupiah(100), "seratus rupiah");
        assert_eq!(rupiah(111), "seratus sebelas rupiah");
        assert_eq!(rupiah(250), "dua ratus lima puluh rupiah");
    }

    #[test]
    fn ribu_juta_miliar() {
        assert_eq!(rupiah(1_000), "seribu rupiah");
        assert_eq!(rupiah(1_500), "seribu lima ratus rupiah");
        assert_eq!(rupiah(75_000), "tujuh puluh lima ribu rupiah");
        assert_eq!(rupiah(100_000), "seratus ribu rupiah");
        assert_eq!(rupiah(1_000_000), "satu juta rupiah");
        assert_eq!(
            rupiah(2_250_000),
            "dua juta dua ratus lima puluh ribu rupiah"
        );
        assert_eq!(
            rupiah(5_750_000),
            "lima juta tujuh ratus lima puluh ribu rupiah"
        );
        assert_eq!(rupiah(1_001_000), "satu juta seribu rupiah");
        assert_eq!(rupiah(2_000_000_000), "dua miliar rupiah");
        assert_eq!(rupiah(3_000_000_000_000), "tiga triliun rupiah");
    }

    #[test]
    fn ribuan() {
        assert_eq!(format_ribuan(0), "0");
        assert_eq!(format_ribuan(999), "999");
        assert_eq!(format_ribuan(1000), "1.000");
        assert_eq!(format_ribuan(2_250_000), "2.250.000");
    }
}
