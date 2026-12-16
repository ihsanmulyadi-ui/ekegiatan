# Backend eKegiatan untuk DEMO lokal (bukan cara pasang produksi; produksi memakai biner musl + PM2).
FROM rust:1-bookworm AS bangun
WORKDIR /src
COPY backend/Cargo.toml backend/Cargo.lock ./backend/
COPY backend/src ./backend/src
COPY backend/migrations ./backend/migrations
COPY backend/templat ./backend/templat
COPY backend/tests ./backend/tests
RUN cd backend && cargo build --release --bin kegiatan-api

FROM debian:bookworm-slim
RUN apt-get update \
 && apt-get install -y --no-install-recommends ca-certificates postgresql-client \
 && rm -rf /var/lib/apt/lists/*
COPY --from=bangun /src/backend/target/release/kegiatan-api /usr/local/bin/kegiatan-api
COPY dev/inti-tiruan-pasca-migrasi.sql dev/data-demo.sql /demo/
COPY demo/mulai-backend.sh /usr/local/bin/mulai-backend.sh
RUN chmod +x /usr/local/bin/mulai-backend.sh && mkdir -p /data/berkas
CMD ["/usr/local/bin/mulai-backend.sh"]
