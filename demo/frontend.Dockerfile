# Frontend eKegiatan untuk DEMO lokal.
FROM oven/bun:1 AS bangun
WORKDIR /app
COPY frontend/package.json frontend/bun.lock ./
RUN bun install --frozen-lockfile
COPY frontend/ ./
# Rewrites Next.js dibakukan saat build: arahkan ke nama layanan di jaringan Docker.
ENV NEXT_TELEMETRY_DISABLED=1 \
    NEXT_PUBLIC_BASE_PATH=/kegiatan \
    NEXT_PUBLIC_API_URL=/kegiatan \
    BACKEND_ORIGIN=http://backend:8085 \
    INTI_TIRUAN_ORIGIN=http://inti:8090
RUN bun run build

FROM oven/bun:1
WORKDIR /app
ENV NODE_ENV=production NEXT_TELEMETRY_DISABLED=1
COPY --from=bangun /app ./
EXPOSE 3000
CMD ["bunx", "next", "start", "-H", "0.0.0.0", "-p", "3000"]
