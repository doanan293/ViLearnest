# API

Rules: `docs/engineering-guide.md`, sections "API layers" to "Database".

- `cargo clippy --workspace --all-targets -- -D warnings` and `cargo nextest run` for quick feedback
- Add a dependency with `cargo add -p api-<layer> <crate>`; the layer decides what is allowed
- Unit tests sit beside the code, tests with a database or HTTP in the crate's `tests/`
