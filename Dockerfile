# ============================================================
# ff-signal-sf1 — Dockerfile (v7 — Correction chargement .so)
# ============================================================

# --- Stage 1: Build Rust native module ---
FROM rust:1.88-slim-bookworm AS rust-builder

WORKDIR /app/native

RUN apt-get update && apt-get install -y --no-install-recommends \
pkg-config \
libssl-dev \
&& rm -rf /var/lib/apt/lists/*

COPY native/Cargo.toml native/build.rs ./
COPY native/src ./src/

RUN cargo build --release

# --- Stage 2: Build TypeScript ---
FROM node:20-slim AS ts-builder

WORKDIR /app

COPY package.json ./
RUN npm install --production=false --legacy-peer-deps

COPY tsconfig.json ./
COPY src/ ./src/
COPY shared/ ./shared/

# Copier le .so compilé dans dist/
COPY --from=rust-builder /app/native/target/release/libff_signal_sf1.so ./dist/
COPY native/index.js ./native/

RUN npm run build:ts

# --- Stage 3: Production ---
FROM node:20-slim

WORKDIR /app

RUN apt-get update && apt-get install -y --no-install-recommends \
ca-certificates \
&& rm -rf /var/lib/apt/lists/*

RUN useradd --create-home --shell /bin/bash appuser

COPY package.json ./
RUN npm install --production --legacy-peer-deps

# Copier les fichiers buildés
COPY --from=ts-builder /app/dist ./dist
COPY --from=ts-builder /app/native ./native
COPY --from=ts-builder /app/shared ./shared

COPY .env.example ./.env.example
RUN if [ ! -f .env ]; then cp .env.example .env; fi

# Créer le dossier data pour le cache local
RUN mkdir -p /app/data

RUN chown -R appuser:appuser /app

USER appuser

EXPOSE 3000

HEALTHCHECK --interval=30s --timeout=5s --start-period=10s --retries=3 \
CMD node -e "require('http').get('http://localhost:3000/health', (r) => { process.exit(r.statusCode === 200 ? 0 : 1); })"

CMD ["node", "dist/main.js"]