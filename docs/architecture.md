# Architecture Overview

**My Ties** is a full-stack web application for mapping both **family trees** (structured, generational genealogy) and **friends & social connections** (organic, clustered relationship webs) in one unified personal graph.

## System Architecture

```mermaid
flowchart LR
    subgraph Client["Frontend (React + TypeScript + Vite)"]
        UI["UI & Inspector<br/>Tailwind CSS + shadcn/ui"]
        Tree["Family Tree Canvas<br/>@xyflow/react + elkjs"]
        Web["Social Web Canvas<br/>react-force-graph-2d"]
        Query["TanStack Query +<br/>Generated OpenAPI Client"]
    end

    subgraph Server["Backend (Rust + Axum)"]
        Router["Axum HTTP Router<br/>/api/v1/*"]
        Auth["Session Auth<br/>tower-sessions + argon2"]
        Services["Domain & Graph Services"]
        OpenAPI["utoipa OpenAPI Spec"]
    end

    subgraph Data["Persistence"]
        PG[("PostgreSQL 16<br/>sqlx + Recursive CTEs")]
    end

    UI --> Query
    Tree --> Query
    Web --> Query
    Query -->|"HTTPS / JSON + Session Cookie"| Router
    Router --> Auth
    Router --> Services
    Services -->|"sqlx compile-time checked SQL"| PG
    Auth -->|"Session store"| PG
    OpenAPI -.->|"openapi-typescript codegen"| Query
```

## Core Design Principles

### 1. One Unified Graph, Two Specialized Visualizations
Family trees and friend networks share the same `people` nodes, but have fundamentally different visual geometries:

- **Family Tree View** requires strict generational alignment, couple pairing, sibling ordering, and clean handling of remarriages and half-siblings. Rendered with **`@xyflow/react` + `elkjs`**.
- **Social Web View** requires organic force-directed clustering by social circles, weighted edge lengths (closeness), and cross-circle bridge visibility (e.g., a college friend who married your cousin). Rendered with **`react-force-graph-2d`**.

Both views query the same PostgreSQL database and link to the same person profiles and shortest-path finder.

### 2. Relational PostgreSQL Over a Dedicated Graph DB
Personal family and social graphs typically contain hundreds to a few thousand people. PostgreSQL handles this scale effortlessly while providing:
- Strict foreign keys, check constraints, and ACID transactions.
- **Recursive CTEs (`WITH RECURSIVE`)** for multi-generation ancestry/descendant traversal and BFS shortest-path ("how am I connected to X?") queries.
- Single-database operational simplicity (sessions, auth, graph data, and search live in one Postgres instance).

### 3. End-to-End Type Safety Across Rust and TypeScript
Rather than manually duplicating API types:
1. Axum request/response DTOs derive `serde::Serialize`/`Deserialize` and `utoipa::ToSchema`.
2. The backend exposes `/api-docs/openapi.json` (and can export the spec via a CLI flag/binary for CI).
3. The frontend runs `openapi-typescript` to generate strongly typed TypeScript interfaces consumed by a thin fetch wrapper and TanStack Query hooks.

### 4. Strict Tenant Isolation & Privacy by Default
Personal relationship data is sensitive. Every domain table (`people`, `unions`, `relationships`, `circles`, `life_events`) carries an `owner_id` referencing `users.id`. Every query filters by the authenticated user's `owner_id`, and cross-owner references are rejected at both the service and database levels.

## Technology Stack

| Layer | Technology | Rationale |
|---|---|---|
| **Database** | PostgreSQL 16 | ACID integrity, JSONB flexibility, recursive CTEs for graph traversal |
| **Backend** | Rust + Axum + Tokio | High performance, strong type safety, low memory footprint |
| **DB Driver** | `sqlx` (async Postgres) | Compile-time SQL verification, built-in migrations |
| **Auth** | `argon2` + `tower-sessions` (`sqlx` store) | Secure `HttpOnly`, `SameSite=Lax` cookie sessions; no tokens in `localStorage` |
| **API Docs / Types** | `utoipa` + `openapi-typescript` | Single source of truth for REST contracts |
| **Frontend** | React 19 + TypeScript + Vite | Fast SPA dev experience; best interactive graph library ecosystem |
| **Styling & UI** | Tailwind CSS v4 + shadcn/ui | Composable, accessible drawers, modals, and command palettes |
| **Routing & Data** | TanStack Router + TanStack Query | Type-safe URL state (view, root person, filters) + smart server caching |
| **Family Canvas** | `@xyflow/react` + `elkjs` | Custom interactive person cards with deterministic generational layouts |
| **Social Canvas** | `react-force-graph-2d` | Smooth HTML5 canvas force-directed rendering for organic friend webs |

## Planned Monorepo Layout

```text
my-ties/
├── README.md
├── AGENTS.md
├── CLAUDE.md
├── docker-compose.yml              # Local PostgreSQL 16
├── docs/                           # Design & specification documents
│   ├── architecture.md
│   ├── database-schema.md
│   ├── api-spec.md
│   ├── frontend-design.md
│   └── roadmap.md
├── backend/                        # Rust + Axum API crate
│   ├── Cargo.toml
│   ├── migrations/                 # Sequential SQLx migrations
│   └── src/
│       ├── main.rs                 # App startup, config, server bootstrap
│       ├── config.rs               # Environment configuration
│       ├── error.rs                # Unified AppError -> HTTP JSON response
│       ├── auth/                   # Password hashing, session extractor
│       ├── db/                     # Pool setup + query modules
│       ├── models/                 # Domain structs & API DTOs (utoipa)
│       ├── routes/                 # Axum route handlers grouped by resource
│       └── services/               # Graph traversal, pathfinding, validation
└── frontend/                       # React + TypeScript + Vite SPA
    ├── package.json
    ├── vite.config.ts
    └── src/
        ├── api/                    # Generated OpenAPI types + client + Query hooks
        ├── components/             # Shared UI primitives & Person Inspector drawer
        ├── features/
        │   ├── auth/               # Login / Register flows
        │   ├── family-tree/        # React Flow + ELKjs layout engine & node cards
        │   ├── social-web/         # Force-directed graph & circle filters
        │   ├── directory/          # Searchable table/grid & bulk quick-add
        │   └── path-finder/        # "How are we connected?" modal & highlight
        ├── routes/                 # TanStack Router definitions
        └── stores/                 # Lightweight UI-only state (selection, viewport)
```

## Authentication & Request Lifecycle

1. User signs up (`POST /api/v1/auth/register`) or logs in (`POST /api/v1/auth/login`).
2. Axum verifies the password with **Argon2id** and writes a session record to PostgreSQL via `tower-sessions`.
3. Response sets an `HttpOnly`, `SameSite=Lax`, `Secure` (in production) session cookie.
4. Subsequent API requests pass through an `AuthUser` Axum extractor that validates the session and injects `user_id` into the handler.
5. In local development, Vite proxies `/api` to Axum (`http://localhost:8080`) so cookies work seamlessly on the same origin without CORS friction.

## Deployment Model

Two clean deployment options are supported without code changes:
- **Single-binary / single-container**: Build `frontend/dist` and serve static assets via Axum's `tower_http::services::ServeDir` with SPA fallback to `index.html`, backed by managed PostgreSQL.
- **Split hosting**: Deploy the Vite static bundle to Cloudflare Pages / Vercel / Nginx and run the Axum binary behind a reverse proxy on Fly.io / Railway / VPS, sharing a domain (e.g., `app.example.com` + `app.example.com/api`).
