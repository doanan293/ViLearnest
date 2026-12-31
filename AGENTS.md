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

## Commands

- `npm install`: install everything, git hooks included; Rust comes from `rustup`
- `npm run verify`: every static check and unit test for both languages
- `npm run check:fix`: format and apply safe fixes
- `npm run openapi` then `npm run openapi:types`: after a change to the API, renew its document and types
- `npm run dev`: start PostgreSQL, the file storage, the API and the web, all on this computer
- `npm run test:backend:db`, `test:e2e`, `test:api:core`: need the database of `npm run dev:stack`, see `docs/testing/`
- Trying something on the live site: `docs/testing/live-admin.md`

### API, in `apps/backend`

- `cargo` commands run in that folder, `npm run` commands in the root
- `cargo clippy --workspace --all-targets -- -D warnings` and `cargo nextest run`: quick feedback
- `cargo add -p backend-<layer> <crate>`: add a dependency; the layer decides what is allowed
- `npm run sqlx`: after changing SQL, renew `.sqlx`; needs `sqlx-cli` 0.9.1
- `npm run migrate`: apply the migrations. A new one is a new file in `migrations/`
- Unit tests sit beside the code. A crate's other tests are modules of one program, `tests/all/`

### Web, in `apps/web`

- `npm run typecheck` and `npm test` in that folder: quick feedback
- Check a visible change in both languages, light and dark, at phone and desktop width
- Next.js here is newer than what you may know: read `node_modules/next/dist/docs/` first

### Shared code, in `packages`

- A package never imports `apps/` or `bruno/`
- A new rule in `repo-checks` needs a test with a bad example

## Workflow

- Before saying a task is done, run `npm run verify`. It must pass.
- When a check fails, fix the code. Never bypass a hook (`--no-verify`), silence a rule or loosen one.
- Commit with a Conventional Commit subject. Push only when asked. There are no pull requests: CI runs on every push.
- Never read, print or commit `.env` files. The only one is in the root, and local work needs none
- Follow the current plan in `docs/superpowers/plans/`.
- When a skill and the engineering guide disagree, the guide wins.
- When a requirement is unclear, ask.
