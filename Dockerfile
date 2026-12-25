# Stage 1: Build compiled Vite SPA assets
FROM node:24-alpine AS frontend-builder
WORKDIR /app/frontend
COPY frontend/package.json frontend/package-lock.json ./
RUN npm ci
COPY frontend/ ./
RUN npm run build

# Stage 2: Build release Rust + Axum binary
FROM rust:1-bookworm AS backend-builder
WORKDIR /app/backend
COPY backend/Cargo.toml backend/Cargo.lock ./
# Cache dependency compilation
RUN mkdir -p src/bin && echo "fn main() {}" > src/main.rs && echo "fn main() {}" > src/bin/export_openapi.rs && echo "" > src/lib.rs
RUN cargo build --release --bin my-ties-api && rm -rf src target/release/deps/my_ties_api*
COPY backend/ ./
RUN cargo build --release --bin my-ties-api

# Stage 3: Minimal production runtime (Axum serves both /api/v1/* and compiled SPA)
FROM debian:bookworm-slim AS runtime
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates curl && rm -rf /var/lib/apt/lists/*
RUN useradd --create-home --shell /usr/sbin/nologin myties

WORKDIR /app
COPY --from=backend-builder /app/backend/target/release/my-ties-api /app/my-ties-api
COPY --from=frontend-builder /app/frontend/dist /app/static
RUN mkdir -p /app/uploads && chown -R myties:myties /app

USER myties
ENV API_HOST=0.0.0.0 \
    API_PORT=8080 \
    STATIC_DIR=/app/static \
    UPLOAD_DIR=/app/uploads \
    SESSION_SECURE=true \
    RUST_LOG=my_ties_api=info,tower_http=info

EXPOSE 8080

HEALTHCHECK --interval=30s --timeout=5s --start-period=10s --retries=3 \
    CMD curl -fsS http://127.0.0.1:8080/health || exit 1

CMD ["/app/my-ties-api"]
