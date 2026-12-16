#!/bin/bash
# Klik dua kali untuk menjalankan DEMO eKegiatan (butuh Docker Desktop).
cd "$(dirname "$0")"
export PATH="/usr/local/bin:/opt/homebrew/bin:/Applications/Docker.app/Contents/Resources/bin:$PATH"
ALAMAT="http://localhost:3000/kegiatan/dashboard"

garis() { echo "=============================================================="; }
garis; echo "  DEMO eKegiatan — FK Unisba (data fiktif)"; garis

if ! command -v docker >/dev/null 2>&1; then
  echo ""
  echo "Docker Desktop belum terpasang."
  echo "Unduh dari https://www.docker.com/products/docker-desktop/ lalu jalankan file ini lagi."
  echo ""; read -r -p "Tekan Enter untuk menutup..." _; exit 1
fi

if ! docker info >/dev/null 2>&1; then
  echo "Membuka Docker Desktop... (tunggu sampai ikon paus di bar menu berhenti bergerak)"
  open -a Docker
  n=0
  until docker info >/dev/null 2>&1; do
    n=$((n + 1)); if [ $n -gt 90 ]; then echo "Docker Desktop belum siap. Buka Docker Desktop manual lalu coba lagi."; read -r -p "Enter..." _; exit 1; fi
    sleep 2
  done
fi

echo ""
echo "Menyiapkan & menyalakan aplikasi..."
echo "PERTAMA KALI: proses ini bisa 10–20 menit (mengunduh & membangun aplikasi)."
echo "Berikutnya: kurang dari 1 menit."
echo ""
if ! docker compose up -d --build; then
  echo ""; echo "Gagal menyalakan demo. Kirim tangkapan layar jendela ini ke tim IT / Claude."
  read -r -p "Tekan Enter untuk menutup..." _; exit 1
fi

echo ""
echo "Menunggu aplikasi siap..."
n=0
until curl -fs -o /dev/null http://localhost:3000/kegiatan/api/health; do
  n=$((n + 1)); if [ $n -gt 150 ]; then
    echo "Aplikasi belum merespons setelah 5 menit. Lihat log:  docker compose logs backend"
    read -r -p "Tekan Enter untuk menutup..." _; exit 1
  fi
  sleep 2
done

echo ""
garis
echo "  SIAP!  Membuka $ALAMAT"
echo "  Pilih akun contoh di halaman Masuk (lihat PANDUAN-DEMO.md)."
echo "  Untuk mematikan: klik dua kali HENTIKAN-DEMO.command"
garis
open "$ALAMAT"
read -r -p "Tekan Enter untuk menutup jendela ini (demo tetap berjalan)..." _
