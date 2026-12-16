# Server login TIRUAN fk-apps untuk DEMO lokal (tidak dipakai di produksi).
FROM oven/bun:1
WORKDIR /app
COPY dev/inti-tiruan/ ./
ENV INTI_HOST=0.0.0.0 INTI_PORT=8090
CMD ["bun", "run", "server.ts"]
