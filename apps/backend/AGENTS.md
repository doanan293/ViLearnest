# Backend

Rules: `docs/engineering-guide.md`, sections "API layers" to "Database".

- `cargo clippy --workspace --all-targets -- -D warnings` and `cargo nextest run` for quick feedback
- Add a dependency with `cargo add -p backend-<layer> <crate>`; the layer decides what is allowed
- Unit tests sit beside the code. A crate's other tests are modules of one program, `tests/all/`
- After changing SQL run `npm run sqlx`, which updates `.sqlx`; it needs `sqlx-cli` 0.9.1
- `npm run test:backend:db`: tests in `infra/tests`. They need the local test database; each test gets its own
- A migration is a new file in `migrations/`; `cargo run -p backend-http --bin migrate` applies it
