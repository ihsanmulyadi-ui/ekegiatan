#!/bin/bash
# Menghapus SEMUA data demo dan kembali ke data contoh awal pada penyalaan berikutnya.
cd "$(dirname "$0")"
export PATH="/usr/local/bin:/opt/homebrew/bin:/Applications/Docker.app/Contents/Resources/bin:$PATH"
echo "Ini akan menghapus semua perubahan selama demo (kegiatan baru, persetujuan, berkas)."
read -r -p "Ketik YA lalu Enter untuk melanjutkan: " jawab
if [ "$jawab" = "YA" ]; then
  docker compose down -v && echo "Data demo direset. Jalankan JALANKAN-DEMO.command untuk mulai lagi."
else
  echo "Dibatalkan."
fi
read -r -p "Tekan Enter untuk menutup..." _
