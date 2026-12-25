# AGENTS.md

Authoritative engineering guide for AI coding agents working in **My Ties** (`my-ties`).

## Project Overview

**My Ties** is a full-stack web application for mapping family trees and social/friend networks in a single personal graph:
- **Database**: PostgreSQL 16 (managed with `sqlx` migrations)
- **Backend**: Rust + Axum (`/api/v1/*`, `sqlx`, `tower-sessions`, `argon2`, `utoipa`)
- **Frontend**: React 19 + TypeScript + Vite (Tailwind CSS v4, shadcn/ui, TanStack Router, TanStack Query, `@xyflow/react` + `elkjs`, `react-force-graph-2d`)

## Source-of-Truth Documentation

Read the relevant design doc before implementing or modifying a subsystem:
- `docs/architecture.md` — System boundaries, auth flow, monorepo layout, deployment
- `docs/database-schema.md` — Tables, enums, constraints, indexes, recursive CTE queries
- `docs/api-spec.md` — Endpoint paths, payloads, error format, OpenAPI contract
- `docs/frontend-design.md` — Views, canvas engines, state ownership, typegen workflow
- `docs/roadmap.md` — Phased delivery plan (Phase 0–4)

When a deliberate architectural change diverges from `docs/`, update the corresponding doc in the same change so design docs stay accurate.

## Non-Negotiable Domain Invariants

1. **Strict Tenant Isolation**:
   - Every domain table (`people`, `unions`, `relationships`, `circles`, `life_events`) is scoped by `owner_id`.
   - Every read, update, delete, and graph traversal MUST filter by the authenticated user's `owner_id`.
   - Never allow linking a person, union, or circle belonging to a different `owner_id`. Return `404 Not Found` (not `403`) for foreign IDs to avoid leaking existence.
2. **Family vs. Social Modeling Separation**:
   - Model family structure exclusively via `unions` + `union_children` (supports couples, remarriages, single parents via `partner_b_id IS NULL`, and adopted/step/foster children). Never add duplicate `parent_of` rows to `relationships`.
   - Model non-family ties (`dating` for boyfriend/girlfriend, `ex_partner`, `friend`, `colleague`, `classmate`, `mentor`, `introduced_by`, etc.) in `relationships`. Use a single undirected `dating` (or `ex_partner`) row rather than duplicating directed `boyfriend`/`girlfriend` rows.
3. **Graph Integrity & Canonical Ordering**:
   - No self-loops (`partner_a_id <> partner_b_id`, `person_a_id <> person_b_id`).
   - Canonicalize undirected pairs before insert/update:
     - In `unions`, when `partner_b_id IS NOT NULL`, enforce `partner_a_id < partner_b_id`.
     - In `relationships`, when `is_directed = false`, enforce `person_a_id < person_b_id`.
   - Reject biological parent-child cycles before inserting into `union_children`.
   - Each user may have at most one `people` row with `is_self = true`.
4. **Authentication Security**:
   - Hash passwords with **Argon2id**.
   - Use server-side `HttpOnly`, `SameSite=Lax` (`Secure` in production) session cookies via `tower-sessions` backed by PostgreSQL. Do not store auth tokens in `localStorage`.

## Backend Guidelines (`backend/`)

- **Layered Structure**: Keep HTTP parsing/extractors in `routes/`, graph algorithms & cross-table business rules in `services/`, and SQL queries in `db/`.
- **Error Handling**: Map all failures through a centralized `AppError` implementing `axum::response::IntoResponse`, returning the unified error envelope defined in `docs/api-spec.md`:
  `{ "error": { "code": "...", "message": "...", "details": ... } }`.
- **SQL & Migrations**:
  - Never modify an already-applied migration file; create a new sequential SQLx migration instead.
  - Prefer `sqlx::query!` / `sqlx::query_as!` for compile-time SQL checking (or keep `.sqlx/` offline metadata updated if offline builds are enabled).
  - Generate primary keys in Rust using `uuid::Uuid::now_v7()`.
  - Use explicit transactions (`pool.begin()`) for multi-step mutations (e.g., user registration + `is_self` person creation, `/quick-family`).
- **OpenAPI Contract**:
  - Annotate every API request/response DTO with `#[derive(utoipa::ToSchema)]` and every handler with `#[utoipa::path(...)]`.
  - Keep `/api-docs/openapi.json` complete so the frontend can regenerate TypeScript types cleanly.
- **Verification**:
  - Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test` before completing backend work.

## Frontend Guidelines (`frontend/`)

- **Generated API Types**:
  - Generate `src/api/schema.d.ts` from the backend OpenAPI spec via `openapi-typescript`. **Never hand-edit generated schema files.**
- **State Ownership**:
  - Use **TanStack Query** for all server/graph state. Invalidate relevant query keys (`['people']`, `['graph']`, etc.) after mutations rather than duplicating server data in global client stores.
  - Use **TanStack Router** search params for shareable canvas state (`selectedPersonId`, `rootPersonId`, active circles, `includeFamily`).
- **Canvas Separation**:
  - **Family Tree (`/tree`)**: Use `@xyflow/react` + `elkjs` (`layered`, top-to-bottom). Keep layout calculation in a pure helper module independent of React components so it can be unit-tested.
  - **Social Web (`/web`)**: Use `react-force-graph-2d` with HTML5 canvas rendering and smooth filtering by circles and closeness.
- **UI & Accessibility**:
  - Use Tailwind CSS v4 utilities and shadcn/ui primitives.
  - Keep the Person Inspector as a non-destructive slide-over drawer so users do not lose canvas zoom/pan position.
- **Verification**:
  - Run TypeScript typecheck (`npm run typecheck` / `tsc --noEmit`), linter (`npm run lint`), and tests/build (`npm run build`) before completing frontend work.

## General Workflow Rules

- Prefer small, cohesive vertical slices aligned with `docs/roadmap.md`.
- Do not commit secrets, `.env` files, or local database dumps (keep `.env.example` updated instead).
- Write tests for critical invariants: tenant isolation, canonical edge ordering, cycle rejection, shortest-path CTE accuracy, and ELK tree layout transformation.
