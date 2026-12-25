# Production Deployment Guide

My Ties supports two production deployment models using the same codebase:

1. **Single-Container Build (Recommended)**: One Docker image runs the Axum binary, serving both `/api/v1/*` and the compiled Vite SPA (`STATIC_DIR=/app/static`) with automatic SPA fallback to `index.html`.
2. **Split Hosting**: Host `frontend/dist` on a static CDN (Cloudflare Pages, Vercel, Netlify, or Nginx) and run `my-ties-api` behind a reverse proxy on a VPS, Fly.io, or Railway.

---

## Option 1: Single-Container Docker Compose

1. Create a production `.env` file on your server:
   ```bash
   POSTGRES_USER=myties
   POSTGRES_PASSWORD=replace-with-a-strong-random-password
   POSTGRES_DB=my_ties
   APP_PORT=8080
   SESSION_SECURE=true
   CORS_ORIGIN=https://myties.example.com
   ```
2. Build and launch:
   ```bash
   docker compose -f docker-compose.prod.yml up -d --build
   ```
3. Put a TLS-terminating reverse proxy (Caddy, Nginx, or Traefik) in front of `127.0.0.1:8080` so HTTPS is enforced and `Secure` session cookies work properly.

Example **Caddyfile**:
```caddy
myties.example.com {
    reverse_proxy 127.0.0.1:8080
}
```

---

## Option 2: Split Frontend + Backend

- **Backend**: Run `my-ties-api` without `STATIC_DIR` set, configuring `CORS_ORIGIN=https://app.example.com`, `SESSION_SECURE=true`, and `DATABASE_URL` pointing to managed PostgreSQL 16 (Neon, Supabase, RDS, etc.).
- **Frontend**: Run `npm run build` in `frontend/` and deploy `frontend/dist/`. Proxy `/api/*` and `/health` from the same origin to the Axum server so `SameSite=Lax` `HttpOnly` session cookies work without cross-site cookie issues.

---

## Environment Variables Reference

| Variable | Required | Default | Notes |
|---|---|---|---|
| `DATABASE_URL` | Yes | — | PostgreSQL 16 connection string |
| `API_HOST` | No | `127.0.0.1` | Use `0.0.0.0` inside containers |
| `API_PORT` | No | `8080` | HTTP listen port |
| `SESSION_SECURE` | No | `false` | **Must be `true` in production behind HTTPS** |
| `CORS_ORIGIN` | No | `http://localhost:5173` | Exact frontend origin |
| `UPLOAD_DIR` | No | `./uploads` | Persistent volume for uploaded profile avatars |
| `STATIC_DIR` | No | *(unset)* | Path to compiled `frontend/dist` for single-container serving |
| `RUST_LOG` | No | `my_ties_api=debug,...` | Tracing filter (use `info` in production) |

---

## Backups & Upgrades

- **Migrations**: `my-ties-api` runs SQLx migrations automatically on startup before binding its HTTP listener.
- **Database Backups**: Schedule `pg_dump` against PostgreSQL plus a copy of `UPLOAD_DIR`, or use the in-app lossless JSON export (`/api/v1/data/export/json`) and GEDCOM export (`/api/v1/data/export/gedcom`).
