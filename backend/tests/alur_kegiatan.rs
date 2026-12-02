//! Uji integrasi alur eKegiatan terhadap Postgres sungguhan.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod umum;

use axum::http::StatusCode;
use serde_json::json;

macro_rules! siap {
    () => {
        match umum::siapkan().await {
            Some(u) => u,
            None => {
                eprintln!("TEST_DATABASE_URL tidak diatur: uji integrasi dilewati");
                return;
            }
        }
    };
}

#[tokio::test]
async fn health_dan_tanpa_token() {
    let u = siap!();
    let (s, v) = u.kirim(None, "GET", "/api/health", None).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(v["db"], "ok");
    let (s, v) = u.kirim(None, "GET", "/api/kegiatan", None).await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);
    assert_eq!(v["kode"], "TIDAK_MASUK");
}

#[tokio::test]
async fn token_palsu_dan_issuer_salah_ditolak() {
    let u = siap!();
    let t = u.token("dosen1").await;
    // Rusak satu karakter di tengah tanda tangan (bukan karakter terakhir base64 yang
    // hanya membawa sebagian bit).
    let titik = t.rfind('.').unwrap() + 10;
    let mut rusak: Vec<char> = t.chars().collect();
    rusak[titik] = if rusak[titik] == 'A' { 'B' } else { 'A' };
    let rusak: String = rusak.into_iter().collect();
    let (s, _) = u.kirim(Some(&rusak), "GET", "/api/auth/me", None).await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);
    let lain = u.token_klaim(json!({
        "iss": "https://penipu.test", "sub": "00000000-0000-4000-8000-000000000008",
        "izin": ["kegiatan:buka"], "exp": chrono::Utc::now().timestamp() + 600
    }));
    let (s, _) = u.kirim(Some(&lain), "GET", "/api/auth/me", None).await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);
    let kedaluwarsa = u.token_klaim(json!({
        "iss": umum::ISSUER, "sub": "00000000-0000-4000-8000-000000000008",
        "izin": ["kegiatan:buka"], "exp": chrono::Utc::now().timestamp() - 3600
    }));
    let (s, _) = u
        .kirim(Some(&kedaluwarsa), "GET", "/api/auth/me", None)
        .await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn me_dan_menu_disaring_izin() {
    let u = siap!();
    let t = u.token("dosen1").await;
    let (s, me) = u.kirim(Some(&t), "GET", "/api/auth/me", None).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(me["username"], "dosen1");
    let (_, menu) = u.kirim(Some(&t), "GET", "/api/menus", None).await;
    let label: Vec<&str> = menu
        .as_array()
        .unwrap()
        .iter()
        .map(|m| m["label"].as_str().unwrap())
        .collect();
    assert!(label.contains(&"Kegiatan"));
    assert!(
        !label.contains(&"Pengaturan"),
        "pegawai biasa tidak melihat menu pengaturan"
    );
    let (s, _) = u
        .kirim(Some(&t), "GET", "/api/pengaturan/posisi", None)
        .await;
    assert_eq!(s, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn alur_lengkap_dengan_revisi_hanya_saya() {
    let u = siap!();
    let dosen = u.token("dosen1").await;
    let kaunit = u.token("kaunit").await;
    let wadek = u.token("wadek1").await;
    let wadek2 = u.token("wadek2").await;
    let dekan = u.token("dekan").await;

    let body = u
        .tor_contoh("Uji alur revisi saya", true, "2026-01-10")
        .await;
    let (s, d) = u
        .kirim(Some(&dosen), "POST", "/api/kegiatan", Some(body.clone()))
        .await;
    assert_eq!(s, StatusCode::CREATED, "{d}");
    let id = d["id"].as_str().unwrap().to_string();

    let (s, d) = u
        .kirim(
            Some(&dosen),
            "POST",
            &format!("/api/kegiatan/{id}/ajukan"),
            Some(json!({"versi": d["versi"]})),
        )
        .await;
    assert_eq!(s, StatusCode::OK, "{d}");
    assert_eq!(d["menunggu"]["tingkat"], 3);

    // Wadek tidak bisa melompati Ketua Unit; Wadek lain tidak bisa menyetujui sama sekali.
    let v = d["versi"].clone();
    let (s, _) = u
        .kirim(
            Some(&wadek),
            "POST",
            &format!("/api/kegiatan/{id}/keputusan"),
            Some(json!({"tahap":"tor","keputusan":"setujui","versi":v})),
        )
        .await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    let (s, _) = u
        .kirim(
            Some(&wadek2),
            "POST",
            &format!("/api/kegiatan/{id}/keputusan"),
            Some(json!({"tahap":"tor","keputusan":"setujui","versi":v})),
        )
        .await;
    assert!(s == StatusCode::FORBIDDEN || s == StatusCode::NOT_FOUND);

    let (s, d) = u
        .kirim(
            Some(&kaunit),
            "POST",
            &format!("/api/kegiatan/{id}/keputusan"),
            Some(json!({"tahap":"tor","keputusan":"setujui","versi":v})),
        )
        .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(d["menunggu"]["tingkat"], 2);

    // Versi usang ditolak
    let (s, e) = u
        .kirim(
            Some(&wadek),
            "POST",
            &format!("/api/kegiatan/{id}/keputusan"),
            Some(json!({"tahap":"tor","keputusan":"setujui","versi":v})),
        )
        .await;
    assert_eq!(s, StatusCode::CONFLICT);
    assert_eq!(e["kode"], "VERSI_BENTROK");

    // Revisi wajib memilih jalur karena ada Ketua Unit di bawah Wadek
    let v = d["versi"].clone();
    let (s, e) = u
        .kirim(
            Some(&wadek),
            "POST",
            &format!("/api/kegiatan/{id}/keputusan"),
            Some(json!({"tahap":"tor","keputusan":"revisi","catatan":"Perbaiki","versi":v})),
        )
        .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(e["details"]["kembali_ke"].is_string());
    let (s, d) = u.kirim(Some(&wadek), "POST", &format!("/api/kegiatan/{id}/keputusan"), Some(json!({"tahap":"tor","keputusan":"revisi","catatan":"Perbaiki","kembali_ke":"saya","versi":v}))).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(d["status"], "revisi_tor");

    let mut ubah = body.clone();
    ubah["versi"] = d["versi"].clone();
    ubah["tempat"] = json!("Aula Lt. 2");
    let (s, d) = u
        .kirim(
            Some(&dosen),
            "PUT",
            &format!("/api/kegiatan/{id}"),
            Some(ubah),
        )
        .await;
    assert_eq!(s, StatusCode::OK, "{d}");
    let (_, d) = u
        .kirim(
            Some(&dosen),
            "POST",
            &format!("/api/kegiatan/{id}/ajukan"),
            Some(json!({"versi": d["versi"]})),
        )
        .await;
    assert_eq!(
        d["menunggu"]["tingkat"], 2,
        "revisi 'hanya saya' langsung kembali ke Wakil Dekan"
    );

    let (_, d) = u
        .kirim(
            Some(&wadek),
            "POST",
            &format!("/api/kegiatan/{id}/keputusan"),
            Some(json!({"tahap":"tor","keputusan":"setujui","versi":d["versi"]})),
        )
        .await;
    assert_eq!(d["menunggu"]["tingkat"], 1);
    let (s, d) = u
        .kirim(
            Some(&dekan),
            "POST",
            &format!("/api/kegiatan/{id}/keputusan"),
            Some(json!({"tahap":"tor","keputusan":"setujui","versi":d["versi"]})),
        )
        .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(d["status"], "disetujui");
    assert_eq!(d["fase"], "perlu_laporan");

    // Terkunci setelah disetujui
    let mut ubah = body.clone();
    ubah["versi"] = d["versi"].clone();
    let (s, _) = u
        .kirim(
            Some(&dosen),
            "PUT",
            &format!("/api/kegiatan/{id}"),
            Some(ubah),
        )
        .await;
    assert_eq!(s, StatusCode::CONFLICT);

    // PDF TOR dibuat di server
    let (s, pdf, ct) = u
        .mentah(&dosen, &format!("/api/kegiatan/{id}/dokumen/tor.pdf"))
        .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(ct, "application/pdf");
    assert!(pdf.starts_with(b"%PDF-"));

    // Laporan dengan revisi "bawah" kembali ke tingkat pertama
    let (_, d) = u.kirim(Some(&dosen), "PUT", &format!("/api/kegiatan/{id}/laporan"), Some(json!({"capaian":"<p>a</p>","evaluasi":"<p>b</p>","penutup_laporan":"<p>c</p>","versi":d["versi"]}))).await;
    let (_, d) = u
        .kirim(
            Some(&dosen),
            "POST",
            &format!("/api/kegiatan/{id}/laporan/ajukan"),
            Some(json!({"versi":d["versi"]})),
        )
        .await;
    assert_eq!(d["status"], "menunggu_laporan");
    let (_, d) = u
        .kirim(
            Some(&kaunit),
            "POST",
            &format!("/api/kegiatan/{id}/keputusan"),
            Some(json!({"tahap":"laporan","keputusan":"setujui","versi":d["versi"]})),
        )
        .await;
    let (_, d) = u.kirim(Some(&wadek), "POST", &format!("/api/kegiatan/{id}/keputusan"), Some(json!({"tahap":"laporan","keputusan":"revisi","catatan":"Lengkapi","kembali_ke":"bawah","versi":d["versi"]}))).await;
    let (_, d) = u
        .kirim(
            Some(&dosen),
            "POST",
            &format!("/api/kegiatan/{id}/laporan/ajukan"),
            Some(json!({"versi":d["versi"]})),
        )
        .await;
    assert_eq!(
        d["menunggu"]["tingkat"], 3,
        "revisi 'bawah' kembali ke Ketua Unit"
    );
    let mut d = d;
    for t in [&kaunit, &wadek, &dekan] {
        let (s, baru) = u
            .kirim(
                Some(t),
                "POST",
                &format!("/api/kegiatan/{id}/keputusan"),
                Some(json!({"tahap":"laporan","keputusan":"setujui","versi":d["versi"]})),
            )
            .await;
        assert_eq!(s, StatusCode::OK, "{baru}");
        d = baru;
    }
    assert_eq!(d["status"], "selesai");

    // Riwayat append-only tercatat lengkap
    let (_, r) = u
        .kirim(
            Some(&dosen),
            "GET",
            &format!("/api/kegiatan/{id}/riwayat"),
            None,
        )
        .await;
    assert!(r.as_array().unwrap().len() >= 10);

    // Notifikasi lonceng modul ini sampai ke pengaju
    let (_, n) = u
        .kirim(Some(&dosen), "GET", "/api/notifications", None)
        .await;
    assert!(n["data"].as_array().unwrap().iter().any(|x| x["title"]
        .as_str()
        .unwrap_or("")
        .contains("Uji alur revisi saya")));
}

#[tokio::test]
async fn validasi_dan_sanitasi() {
    let u = siap!();
    let dosen = u.token("dosen1").await;
    let mut body = u.tor_contoh("Uji sanitasi", false, "2027-03-01").await;
    body["pendahuluan"] = json!("<p onclick=\"x()\">Aman<script>alert(1)</script></p>");
    let (s, d) = u
        .kirim(Some(&dosen), "POST", "/api/kegiatan", Some(body.clone()))
        .await;
    assert_eq!(s, StatusCode::CREATED);
    let p = d["pendahuluan"].as_str().unwrap();
    assert!(!p.contains("script") && !p.contains("onclick"));

    body["jam_mulai"] = json!("25:00");
    let (s, e) = u
        .kirim(Some(&dosen), "POST", "/api/kegiatan", Some(body))
        .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(e["details"]["jam_mulai"].is_string());

    // Pegawai lain yang tidak terlibat tidak bisa melihat draf (404)
    let lain = u.token("dosen3").await;
    let id = d["id"].as_str().unwrap();
    let (s, _) = u
        .kirim(Some(&lain), "GET", &format!("/api/kegiatan/{id}"), None)
        .await;
    assert_eq!(s, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn beban_penuh_menolak_pengajuan() {
    let u = siap!();
    let dosen = u.token("dosen1").await;
    let admin = u.token("admin").await;
    let tendik1 = u.id_pengguna("tendik1").await;
    let (s, asal) = u
        .kirim(Some(&admin), "GET", "/api/pengaturan/batas-beban", None)
        .await;
    assert_eq!(s, StatusCode::OK);
    let mut pengecualian = asal["pengecualian"].as_array().unwrap().clone();
    pengecualian.retain(|x| x["user_id"] != tendik1.as_str());
    let mut dengan = pengecualian.clone();
    dengan.push(json!({ "user_id": tendik1, "batas": 0 }));
    let (s, _) = u
        .kirim(
            Some(&admin),
            "PUT",
            "/api/pengaturan/batas-beban",
            Some(json!({"bawaan": asal["bawaan"], "pengecualian": dengan})),
        )
        .await;
    assert_eq!(s, StatusCode::OK);

    // tendik1 hanya dipakai di uji ini agar tidak bentrok dengan uji lain yang berjalan paralel
    let mut body = u.tor_contoh("Uji beban", false, "2027-05-01").await;
    body["panitia"]
        .as_array_mut()
        .unwrap()
        .push(json!({ "posisi_id": u.id_posisi("Konsumsi").await, "user_id": tendik1 }));
    let (_, d) = u
        .kirim(Some(&dosen), "POST", "/api/kegiatan", Some(body))
        .await;
    let id = d["id"].as_str().unwrap().to_string();
    let (s, e) = u
        .kirim(
            Some(&dosen),
            "POST",
            &format!("/api/kegiatan/{id}/ajukan"),
            Some(json!({"versi": d["versi"]})),
        )
        .await;
    let _ = u
        .kirim(
            Some(&admin),
            "PUT",
            "/api/pengaturan/batas-beban",
            Some(json!({"bawaan": asal["bawaan"], "pengecualian": pengecualian})),
        )
        .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(e["kode"], "BEBAN_PENUH");
    let (s, _) = u
        .kirim(
            Some(&dosen),
            "DELETE",
            &format!("/api/kegiatan/{id}?versi={}", d["versi"]),
            None,
        )
        .await;
    assert_eq!(s, StatusCode::NO_CONTENT);
}
