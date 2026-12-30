# Engineering Guide

Every rule ends with the check that enforces it. `[review]` means a person decides.

## Reuse before writing

Take the first that fits:

- What the repository already has: a library, a port and its adapter, a helper [review]
- What the language or framework offers [review]
- A popular library: 5,000 GitHub stars or 100,000 weekly downloads, a release in the last 12
  months, a compatible licence. One with over 1,000,000 weekly downloads and no open advisory may be
  older [review]
- Only then your own code. Never write your own cryptography [review]
- Licences, known vulnerabilities and sources of Rust crates are checked [cargo-deny]

## API layers

```
http ──► application ──► domain
  └────► infra ────────► domain
```

| Crate | Holds | Check |
|---|---|---|
| `domain` | Entities, business rules, ports (traits), errors. No I/O, no async runtime | [repo-checks] |
| `application` | Use cases. Knows only `domain` | [repo-checks] |
| `infra` | Adapters that implement ports: database, payments, files, email | [repo-checks] |
| `http` | Routes, request and response types, error mapping, settings, `main` | [repo-checks] |

- Only `http/src/container.rs` uses `infra`. It builds every adapter and use case by hand
  [repo-checks]
- A feature in `application` or `infra` does not use another feature of the same layer. Share
  through `domain` [repo-checks]
- No `static` client, pool, cache or settings. Pass them in [repo-checks]
- `domain` rules are never repeated in `infra`, `http` or the web [review]

## OOP with structs and traits

- The API is object-oriented, the Rust way: a struct keeps its fields private and offers methods, a
  trait is the interface, and dependencies come in through `new` [review]
- Rust has no inheritance. Share behaviour by holding another struct or by a trait [review]
- State or a dependency means a struct. A port is a trait in `domain`; an adapter is a struct that
  implements it [review]
- One use case per file: a struct with `new(ports…)` and one `execute` method [repo-checks]
- Pure logic is a plain function or a method on an entity [review]
- Permission checks live in use cases, which receive an `Actor`. `http` only finds out who it is
  [review]
- Steps that must succeed together are one repository method with one transaction [review]

```rust
// domain/src/courses/ports.rs
#[async_trait]
pub trait CourseReader: Send + Sync {
    async fn find(&self, id: &CourseId) -> Result<Option<Course>, AppError>;
}

// application/src/courses/get_course.rs
pub struct GetCourse {
    courses: Arc<dyn CourseReader>,
}

impl GetCourse {
    pub fn new(courses: Arc<dyn CourseReader>) -> Self {
        Self { courses }
    }

    pub async fn execute(&self, id: &CourseId) -> Result<Course, AppError> {
        let course = self.courses.find(id).await?;
        course.ok_or_else(|| AppError::not_found("COURSE_NOT_FOUND", "Course not found"))
    }
}
```

## Rust code

- Formatting is not discussed [rustfmt]
- No `unwrap`, `expect`, `panic!`, `todo!` or indexing that can fail, outside tests [clippy]
- Functions have at most 50 statements [repo-checks]
- Functions have at most cognitive complexity 10, nesting 4, 6 parameters and one `bool` parameter
  [clippy]
- Public items, fields included, have a doc comment that says what the name does not [cargo]
- A public function that returns `Result` has an `# Errors` section [clippy]
- Business limits are named constants: no bare number except 0, 1 and 2 in `domain` and
  `application` [repo-checks]
- No `unsafe` [cargo]
- No `#[allow]` or `#[expect]`. A lint that is only noise is switched off once, in the root
  `Cargo.toml`, with its reason [repo-checks]
- No unused code or dependencies [cargo]
- No commented-out code, in TypeScript too [repo-checks]
- Logs use `tracing`, never `println!` [clippy]
- Environment variables are read only by the settings module [clippy]

## Errors and HTTP

- An error carries a kind and a stable `UPPER_SNAKE_CASE` code. One place turns it into
  `application/problem+json` [review]
- A server error never shows its cause to the client; it is logged [review]
- REST and JSON under `/api/v1`. Unknown request fields are refused [review]
- Response types are separate from entities, so a new column never leaks out [review]

## Database

- Existing migrations are never edited. A release only adds; removing comes in a later release
  [review]
- `Course.price` is whole dollars. All other money is integer cents, `amount_minor` [review]

## Web

- `app` holds routes, layouts, metadata and loading. Everything else belongs to a feature or to
  shared code [review]
- Direction: `app` → `features` → `components`, `hooks`, `lib`, `i18n`. No cycles
  [dependency-cruiser]
- A feature is used from outside only through its `index.ts` or `server.ts`, with named exports
  [dependency-cruiser]
- The web never imports API code. It talks to the API over HTTP [dependency-cruiser]
- Only declared packages are imported, and no development package from `src` [dependency-cruiser]
- Data in the browser uses TanStack Query, not hand-written caches [review]
- Text shown to users comes from the `en` and `vi` message files [review]
- `components/ui` is generated by shadcn. Change it only for the theme or an upgrade [review]

## TypeScript code

- Strict types: no `any`, no non-null `!`, checked array access [tsc, biome]
- No `biome-ignore`, `@ts-ignore` or `@ts-nocheck`. `@ts-expect-error` only in tests [repo-checks]
- Functions have at most 50 statements, cognitive complexity 10 and 4 parameters; in `.tsx` files
  also 80 lines, because markup holds no statements [biome]
- Exported functions and classes in `packages/`, `lib/` and `hooks/` have JSDoc [repo-checks]
- A number with a meaning gets a name [review]
- `process.env` only in `env.ts` and configuration files; no `console` in `src` [biome]
- Files are kebab-case; a component file may be PascalCase [biome]
- No unused files, exports or packages [knip]
- Versions are exact, and one package has one version everywhere [repo-checks]

Old files that still break a rule are listed one by one: level `warn` in `biome.json`, and
`packages/repo-checks/legacy-*.json`.

- These lists only get shorter. Never add to them; delete an entry once its file is fixed
  [repo-checks]

## Tests

- Behaviour changes come with a test that failed first [review]
- Use cases and domain rules are tested with hand-written fakes, not mocks of libraries [review]
- Repositories are tested against real PostgreSQL, providers against a local fake server [review]
- Tests create their own rows with new ids and never reset a development database [review]
- Product code never imports tests [dependency-cruiser]
- Jest for logic and components, Playwright for browser journeys, Bruno for HTTP workflows. No other
  test runner [review]

## Security and settings

- No secret in the repository [gitleaks], and no file over 2 MB [repo-checks]
- Dockerfiles follow the usual good practice [hadolint]
- Every variable has a line in the matching `.env.example`, without a value [repo-checks]
- A setting missing in production stops the start and is named. Secrets are never logged [review]
- Test traces and reports can hold session data. They stay local [review]

## Git

- Conventional Commits: `feat:`, `fix:`, `refactor:`, `test:`, `docs:`, `build:` [commitlint]
- One pull request does one thing and lists the commands that were run [review]
