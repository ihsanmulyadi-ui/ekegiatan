#!/usr/bin/env bash
# Menyiapkan ulang basis data pengembangan dari nol:
#   1) skema inti tiruan  2) migrasi modul (lewat backend)  3) data pasca-migrasi.
# Pakai: PGURL_SUPER=postgres://postgres@127.0.0.1:5432 dev/siapkan-db.sh
set -euo pipefail
cd "$(dirname "$0")/.."
SUPER="${PGURL_SUPER:-postgres://postgres@127.0.0.1:5432}"
DB="${DB_NAMA:-kegiatan_dev}"
psql "$SUPER/postgres" -v ON_ERROR_STOP=1 -qc "DROP DATABASE IF EXISTS $DB WITH (FORCE)" -c "CREATE DATABASE $DB"
psql "$SUPER/$DB" -v ON_ERROR_STOP=1 -q -f dev/inti-tiruan.sql
( cd backend && KEGIATAN_HANYA_MIGRASI=true cargo run --quiet --bin kegiatan-api )
psql "$SUPER/$DB" -v ON_ERROR_STOP=1 -q -f dev/inti-tiruan-pasca-migrasi.sql
echo "Basis data $DB siap."
