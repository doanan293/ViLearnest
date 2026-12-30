# ViLearnest

Learning platform: a Next.js web app, a Rust API, and later a React Native app, in one repository.

@docs/engineering-guide.md

## Map

| Folder | What it is |
|---|---|
| `apps/backend/` | The one backend, a monolith: Rust, Axum, Clean Architecture, one crate per layer |
| `apps/web/` | The web app: Next.js, organised by feature |
| `packages/` | Shared TypeScript: API client, compiler settings, repository checks |
| `bruno/` | HTTP tests of the running API |
| `docs/` | Engineering guide, specs, plans, test notes |
| `backend/` | The old Fastify API. Frozen: it is deleted when `apps/backend` replaces it |

## Commands

- `npm install`: install everything, git hooks included; Rust comes from `rustup`
- `npm run verify`: every static check and unit test for both languages
- `npm run check:fix`: format and apply safe fixes
- `npm run openapi` then `npm run openapi:types`: after a change to the API, renew its document and types
- `npm run dev`: start the web and the old API
- `npm run test:backend:db`, `test:integration`, `test:e2e`, `test:api:core`: need a database, see `docs/testing/`

## Workflow

- Before saying a task is done, run `npm run verify`. It must pass.
- When a check fails, fix the code. Never bypass a hook (`--no-verify`), silence a rule or loosen one.
- Commit with a Conventional Commit subject. Push only when asked. There are no pull requests: CI runs on every push.
- Never read, print or commit `.env` files. `backend/.env` points at the live database: do not run
  servers, scripts, migrations or tests with it.
- Follow the current plan in `docs/superpowers/plans/`.
- When a skill and the engineering guide disagree, the guide wins.
- When a requirement is unclear, ask.
