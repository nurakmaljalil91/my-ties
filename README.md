# My Ties

A full-stack personal web application for mapping **family trees** and **friends & social connections** in one unified interactive graph.

> **Project Status**: All roadmap phases (Phase 0–4) complete — Family Tree, Social Web, Boyfriend/Girlfriend & Social Ties, Circles, Shortest-Path Finder, Avatars, Timelines, JSON/GEDCOM Backup & Import, Scoped Read-Only Sharing & Family Suggestions, and Single-Container Production Docker build. See [docs/roadmap.md](docs/roadmap.md).

## Key Features

- **Unified Personal Graph**: Store family members, friends, colleagues, and acquaintances as one connected graph—supporting cross-links like a college friend who married your cousin.
- **Family Tree View**: Structured generational layout powered by `@xyflow/react` + `elkjs`, cleanly modeling couples, remarriages, single parents, half-siblings, and adopted/step relationships.
- **Social Web View**: Interactive force-directed network (`react-force-graph-2d`) clustered by custom **Circles** (e.g., High School, Work, Running Club) with closeness weighting and optional family overlay.
- **Connection Path Finder**: Discover how any two people are connected (`You → cousin → Farah → colleague → Ken`) via PostgreSQL recursive CTE shortest-path queries.
- **Privacy First**: Account-scoped data isolation with `HttpOnly` session cookies and planned lossless JSON + GEDCOM export/import.

## Tech Stack

| Layer | Technologies |
|---|---|
| **Database** | PostgreSQL 16 (recursive CTEs for ancestry & pathfinding) |
| **Backend API** | Rust, Axum, Tokio, SQLx, `tower-sessions`, Argon2id, `utoipa` (OpenAPI) |
| **Frontend** | React 19, TypeScript, Vite, Tailwind CSS v4, shadcn/ui |
| **Routing & Data** | TanStack Router, TanStack Query, `openapi-typescript` |
| **Graph Canvases** | `@xyflow/react` + `elkjs` (Family Tree), `react-force-graph-2d` (Social Web) |

## Repository Structure

```text
my-ties/
├── README.md
├── AGENTS.md                 # Engineering & workflow guidelines for AI agents
├── CLAUDE.md                 # Claude Code entry point (imports AGENTS.md)
├── .env.example              # Environment variable template
├── docker-compose.yml        # Local PostgreSQL 16 (dev + test databases)
├── docker/                   # Postgres initialization scripts
├── docs/                     # Architecture, DB schema, API & UX design specs
├── backend/                  # Rust + Axum REST API & SQLx migrations
└── frontend/                 # React + TypeScript + Vite SPA
```

## Documentation

| Document | Contents |
|---|---|
| [docs/architecture.md](docs/architecture.md) | System architecture, stack decisions, auth flow, monorepo layout, deployment |
| [docs/database-schema.md](docs/database-schema.md) | PostgreSQL ER diagram, DDL specification, modeling invariants, recursive CTE queries |
| [docs/api-spec.md](docs/api-spec.md) | REST API endpoints (`/api/v1/*`), error envelope, pagination, OpenAPI workflow |
| [docs/frontend-design.md](docs/frontend-design.md) | Canvas-first UX, Family Tree vs. Social Web views, state management, typegen |
| [docs/roadmap.md](docs/roadmap.md) | Phased implementation plan (Phase 0 through Phase 4) |
| [docs/deployment.md](docs/deployment.md) | Single-container Docker build, reverse proxy TLS, and production env reference |

## Local Development

```bash
# 1. Configure environment variables
cp .env.example .env

# 2. Start PostgreSQL 16 (creates my_ties and my_ties_test)
docker compose up -d

# 3. Start the Axum API (http://localhost:8080; runs SQLx migrations on startup)
cd backend
cargo run

# 4. Start the Vite frontend (http://localhost:5173, proxies /api -> :8080)
cd frontend
npm install
npm run dev
```

### Regenerating Frontend API Types

```bash
# Export OpenAPI JSON offline from Rust and regenerate TypeScript types
cd backend && cargo run --bin export_openapi -- openapi.json
cd ../frontend && npm run api:generate:local
```

### Local Backups & Restore

Back up your local PostgreSQL database and uploaded avatars into `~/my-ties-backups/` (verified with `pg_restore --list`, automatically pruning backups older than 30 days while always keeping at least the 5 newest):

```bash
# Create a verified backup
./scripts/backup.sh

# Restore a backup (creates a pre-restore safety snapshot first)
./scripts/restore.sh ~/my-ties-backups/my_ties_YYYY-MM-DD_HHMMSS.dump
```

## Contributing & AI Agents

See [AGENTS.md](AGENTS.md) for architecture invariants, coding conventions, schema rules, and verification requirements.
