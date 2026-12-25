# Implementation Roadmap

Each phase delivers a working, testable vertical slice across PostgreSQL, Axum, and React.

---

## Phase 0 — Repository Scaffolding & Auth Foundation
- [x] Add `docker-compose.yml` for local PostgreSQL 16 (with dev and test databases).
- [x] Initialize `backend/` Rust + Axum crate (`sqlx`, `tower-http`, `tower-sessions`, `argon2`, `utoipa`, `tracing`).
- [x] Add initial SQLx migrations for `users`, `people`, `unions`, `union_children`, `relationships`, `circles`, and `person_circles`.
- [x] Implement `/health` and `/api/v1/auth/{register,login,logout,me}` (register auto-creates the user's `is_self = true` person).
- [x] Initialize `frontend/` React + TypeScript + Vite app with Tailwind CSS v4, shadcn/ui, TanStack Router, TanStack Query, and Vite `/api` proxy.
- [x] Wire `openapi-typescript` type generation script and build Login / Register UI.

## Phase 1 — Core People, Family Unions & Interactive Family Tree (MVP)
- [x] Implement backend CRUD for `/api/v1/people`, `/api/v1/unions`, `/api/v1/unions/{id}/children`, and `/api/v1/people/{id}/quick-family`.
- [x] Implement `GET /api/v1/graph/family` with recursive ancestry/descendant depth traversal.
- [x] Build the **Directory View** (`/people`) and **Person Inspector** slide-over drawer.
- [x] Build the **Family Tree View** (`/tree`) using `@xyflow/react` + `elkjs` with custom person cards, union junction nodes, and `+` quick-add family actions.
- [x] Add `Cmd/Ctrl + K` global search palette to jump to any person.

## Phase 2 — Social Connections, Circles & Path Finder
- [x] Implement backend CRUD for `/api/v1/relationships` and `/api/v1/circles` (with member management).
- [x] Implement `GET /api/v1/graph/network`, `GET /api/v1/graph/path` (recursive CTE BFS), and `GET /api/v1/graph/stats`.
- [x] Build the **Social Web View** (`/web`) using `react-force-graph-2d` with circle coloring, closeness edge weights, and family-overlay toggle.
- [x] Build the **Connection Path Finder** ("How am I connected to X?") with step-by-step explanation and canvas path highlighting.

## Phase 3 — Rich Profiles, Timelines & Data Portability
- [x] Add avatar uploads (local disk or S3-compatible object storage with signed/proxied serving).
- [x] Implement `life_events` & `life_event_participants` API and per-person Timeline tab.
- [x] Implement lossless JSON export/import (`/api/v1/data/{export,import}/json`).
- [x] Implement GEDCOM export/import (`/api/v1/data/{export,import}/gedcom`) for interoperability with genealogy tools.

## Phase 4 — Sharing, Privacy & Production Polish
- [x] Read-only share links scoped to a specific family branch or circle (stripping private notes/contact info).
- [x] Optional multi-editor collaboration (invite family members to help fill out a branch via reviewed share-link contributions).
- [x] Production single-container build (Axum serving compiled Vite assets) and deployment docs.
