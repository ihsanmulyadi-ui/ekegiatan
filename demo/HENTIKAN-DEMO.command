#!/bin/bash
# Mematikan demo eKegiatan. Data tetap tersimpan untuk demo berikutnya.
cd "$(dirname "$0")"
export PATH="/usr/local/bin:/opt/homebrew/bin:/Applications/Docker.app/Contents/Resources/bin:$PATH"
docker compose stop && echo "Demo dihentikan. Data tetap tersimpan."
read -r -p "Tekan Enter untuk menutup..." _
