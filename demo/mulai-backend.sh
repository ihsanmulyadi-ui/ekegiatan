#!/bin/sh
# Penyala backend untuk DEMO (dipakai di dalam container Docker).
# 1) tunggu database  2) migrasi  3) data pasca-migrasi + data contoh  4) jalankan server
set -eu
SUPER="${PG_SUPER_URL:?PG_SUPER_URL wajib}"
DATA_DIR="${DEMO_SQL_DIR:-/demo}"
BIN="${KEGIATAN_BIN:-/usr/local/bin/kegiatan-api}"

echo "[demo] menunggu basis data siap..."
i=0
until psql "$SUPER" -qtAc "SELECT 1 FROM pg_roles WHERE rolname = 'kegiatan_app'" 2>/dev/null | grep -q 1; do
  i=$((i + 1))
  if [ "$i" -gt 90 ]; then echo "[demo] basis data tidak siap setelah 3 menit"; exit 1; fi
  sleep 2
done

echo "[demo] menjalankan migrasi..."
KEGIATAN_HANYA_MIGRASI=true "$BIN"

echo "[demo] mengisi data pasca-migrasi & data contoh..."
psql "$SUPER" -v ON_ERROR_STOP=1 -q -f "$DATA_DIR/inti-tiruan-pasca-migrasi.sql"
psql "$SUPER" -v ON_ERROR_STOP=1 -q -f "$DATA_DIR/data-demo.sql"

echo "[demo] backend berjalan di $BIND_ADDR"
exec "$BIN"
