# CLAUDE.md

@AGENTS.md

## Claude Code Notes

- `AGENTS.md` is the single source of truth for project architecture, domain invariants, and coding conventions—follow everything imported above.
- Before starting any feature or refactor, check the corresponding specification in `docs/`:
  - `docs/architecture.md`
  - `docs/database-schema.md`
  - `docs/api-spec.md`
  - `docs/frontend-design.md`
  - `docs/roadmap.md`
- Always verify changes with the appropriate checks before finishing:
  - Backend (`backend/`): `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test`
  - Frontend (`frontend/`): `npm run typecheck && npm run lint && npm run build`
