# Whole-repository refactor: Rust API, feature-based web, enforced rules

Date: 2026-12-30, rewritten the same day when the owner moved the API from Fastify to Rust
Status: approved in chat; implementation plan in docs/superpowers/plans

Items marked **(proposed)** are the author's calls, not the owner's words. Everything else was
decided in chat.

> **Changed after the build:** the owner starts production with a new, empty database and imports the
> sample courses again. Everything below about adopting the Drizzle database, two releases and the old
> column `amount` no longer applies: there is one migration, `0001_schema.sql`, and one release.

## Intent

The owner wants the whole backend rewritten in Rust with Axum. They like Rust and its speed, and
want one quality standard for a repository that is mostly written by coding agents: today few rules
stop an agent from putting code in the wrong place. The model is the owner's
`uv-monorepo-template` (`~/personal/resource/uv-monorepo-template`): a short `AGENTS.md`, one
engineering guide, a named check for each rule, and reuse of popular libraries before new code. A
React Native app will join this repository later.

## Goals

- The API is 100% Rust, including sign-in, in Clean Architecture. No Node process serves the API.
- One monorepo with one web app, one backend and room for one mobile app.
- Every layer rule and most code rules fail a command, so an agent sees its mistake.
- One source of truth for API types: the Rust code, from which web and mobile types are generated.
- A thorough refactor: Bruno, web and the API contract change wherever that gives a better result.

## Non-goals

- Building the mobile app, or installing Expo packages.
- HLS, transcoding, a video worker, private video delivery. They get their own spec.
- New product features or a visual redesign. Pages look and behave the same, apart from caching and
  the fixes listed under "Defects fixed on the way".
- Rewriting the web or the HTTP test tools in Rust.

## Must not happen

- Losing or corrupting users, passwords, linked social accounts, enrollments, payments or progress.
- Changing `/api/v1/webhooks/stripe`, `/api/auth/callback/google` or `/api/auth/callback/github`.
  Stripe and the OAuth providers have them registered.
- Home-made cryptography, or a security-critical library that few people use.
- Making a check pass by loosening it, skipping tests, or adding ignore comments.

## Approaches considered

| Choice | Options | Picked |
|---|---|---|
| Sign-in | Better Auth moved into Next.js; written in Rust; a community Rust port of Better Auth | Written in Rust (owner's pick) from popular libraries. The ports have about 60 to 1,000 downloads a week, too few for security code |
| Framework and database | Axum + SQLx; Axum + SeaORM; Loco | Axum + SQLx (owner's pick): SQL is checked against the schema at build time. SeaORM needs less SQL but finds more mistakes only at run time; Loco brings its own structure, which fights Clean Architecture |
| Layers | Modules in one crate; or one crate per layer | One crate per layer **(proposed)**: a layer cannot use what its `Cargo.toml` does not list, so the compiler enforces the main rule |
| Switch-over | Replace endpoint by endpoint; or build beside the old API and switch once | Build beside, switch once **(proposed)**: two servers sharing sign-in state would be extra work that is then thrown away |
| Hosting | Vercel's native Rust runtime (beta, needs its own crate); a container on Vercel; another host | A container on Vercel **(proposed)**: a normal Axum server that also runs unchanged elsewhere |
| Delivery | Several specs; or one | One spec and one plan (owner's pick) |

## Target layout

```
apps/
  web/                    # Next.js, was frontend/
  mobile/                 # React Native, later, not created now
  backend/                # Rust, replaces the old backend/
    crates/{domain,application,infra,http}/
    migrations/  .env.example  Dockerfile  openapi.json
packages/
  api-client/             # TypeScript types generated from openapi.json, and a typed fetch client
  test-support/           # TypeScript fixtures for browser and HTTP tests
  repo-checks/            # small rule checks no popular tool covers
  tsconfig/               # shared strict compiler settings
bruno/                    # HTTP collections and tooling
docs/                     # engineering-guide.md, testing/, report/, presentation/
Cargo.toml  Cargo.lock  .sqlx/  rust-toolchain.toml  clippy.toml  deny.toml
AGENTS.md  CLAUDE.md  biome.json  lefthook.yml  .dependency-cruiser.cjs
```

There is one web app, one mobile app and one backend (owner's decision). The backend is a monolith:
one program, one database, one deployment. Courses, payments and accounts are modules inside its
crates, not services of their own.

One Cargo workspace covers `apps/*/crates/*`; npm workspaces cover `apps/*`, `packages/*` and
`bruno`. The package manager stays npm (owner's decision). The Rust toolchain version is pinned.
Files that move use `git mv`, in commits that contain only the move and path fixes. The old
`backend/` at the root stays where it is, unchanged, until `apps/backend` replaces it; then it is
deleted.

## API: `apps/backend`

```
http ──► application ──► domain
  └────► infra ────────► domain
```

| Crate | Contains | May use |
|---|---|---|
| `domain` | Entities, business rules, ports (traits), domain errors | `async-trait`, `secrecy`, `serde_json`, `thiserror`, `time`, `url`, `uuid`; no I/O, no async runtime |
| `application` | Use cases | `domain` |
| `infra` | Adapters for the ports: SQLx, Stripe, S3, email, OAuth, password hashing, clock | `domain`, drivers, SDKs |
| `http` | Router, extractors, request and response types, error mapping, settings, `main` | `application`, `domain`; `infra` only in `container.rs` |

Rules:

- One use case per file: a struct that receives its ports in `new` and has one `execute` method.
  Pure rules are functions or methods in `domain`.
- `application/<A>` does not use `application/<B>`; the same for `infra`. An architecture test checks
  this, and that only `container.rs` names `infra`.
- Request and response types live in `http` and are never domain entities. Unknown fields are
  rejected.
- No global state: no `static` client, pool or settings. `container.rs` builds everything by hand.
- Steps that must be atomic stay inside one repository method, as now (reorder with row locks,
  enrollment activation).
- Permission checks live in use cases, which receive an `Actor` (user id and role). `http` only
  establishes who the actor is.
- Domain errors carry a stable `code`. One place maps them to problem responses. No `unwrap`,
  `expect` or `panic!` outside tests.
- SQL uses SQLx's checked macros. The `.sqlx` folder is committed so a build needs no database, and
  CI fails when it is out of date.
- Settings are parsed once at start. In production a missing one stops the start with its name. No
  secret value is ever logged; `secrecy` wraps them.

### Use cases

| Feature | Use cases |
|---|---|
| accounts | `SignUp`, `SendCode`, `VerifyEmail`, `SignInWithPassword`, `SignInWithCode`, `StartSocialSignIn`, `FinishSocialSignIn`, `ResetPassword`, `SignOut`, `GetSession`, `CheckEmailExists` |
| courses | `ListPublishedCourses`, `GetPublicCourse`, `ListAdminCourses`, `ListRecentCourses`, `GetAdminCourse`, `CreateCourse`, `UpdateCourse`, `DeleteCourse`, `CreateChapter`, `DeleteChapter`, `ReorderChapters`, `GetAdminLesson`, `CreateLesson`, `UpdateLesson`, `DeleteLesson`, `ReorderLessons` |
| enrollments | `StartEnrollment`, `ConfirmCheckout`, `HandlePaymentEvent`, `CheckEnrollment`, `ListEnrolledCourses` |
| learning | `GetCourseSidebar`, `GetLessonContent`, `CompleteLesson` |
| profiles | `GetProfile`, `UpdateProfile`, `ListUsers` |
| storage | `CreateUploadUrl`, `DeleteFile` |
| dashboard | `GetDashboardStats`, `GetEnrollmentStats` |

Access to a course depends only on an active enrollment, never on Stripe. The payment port and
`HandlePaymentEvent` use provider-neutral types, because app stores generally require their own billing
and mobile will probably add a second provider.

### Libraries

A library must have at least 5,000 GitHub stars or 100,000 weekly downloads, a release in the last
12 months and a compatible licence. Checked on crates.io on 2026-12-30:

| Need | Library |
|---|---|
| HTTP | `axum`, `tokio`, `tower-http` (CORS, body limits, timeouts, tracing) |
| Database | `sqlx` |
| OpenAPI | `utoipa`, `utoipa-axum` |
| Password hashing | `scrypt` |
| Google and GitHub sign-in | `oauth2` |
| Session cookie | `axum-extra` cookies (`tower-sessions` keeps one opaque bag of data, not a user id and a hashed id) |
| Files | `aws-sdk-s3` |
| Email | `lettre`, through Resend's SMTP service |
| Rate limit | `governor` |
| Stripe | `reqwest`, plus `hmac` and `sha2` for the webhook signature |
| Errors, logs, settings | `thiserror`, `tracing`, `figment`, `secrecy` |
| Tests | `cargo-nextest`, hand-written fakes, and small local Axum servers in place of providers |

`async-stripe` misses the bar (about 74,000 downloads a week, 772 stars, 1.0 not final), so a small
adapter calls the three Stripe endpoints used today (create customer, create and read a checkout
session) with the API version pinned, and checks the webhook signature.

Dates use `time`, because `chrono` is marked as unmaintained (RustSec).

`secrecy` (last release October 2024) and `governor` (16 December 2025) are finished rather than
abandoned. The guide allows a library above 1,000,000 weekly downloads with no open security
advisory to be older than 12 months **(proposed)**. The plan checks every library it adds against
the bar, including ones not listed here.

## Authentication

Owned by the Rust API. Sign-up, OTP, password, Google and GitHub flows look the same to users.

| Today (`/api/auth`) | New (`/api/v1/auth`) |
|---|---|
| `POST /sign-up/email` | `POST /sign-up` |
| `POST /email-otp/send-verification-otp`, `/email-otp/request-password-reset` | `POST /codes` with `{ email, purpose }`: `verify-email`, `sign-in` or `reset-password` |
| `POST /email-otp/verify-email` | `POST /verify-email` |
| `POST /sign-in/email` | `POST /sign-in/password` |
| `POST /sign-in/email-otp` | `POST /sign-in/code` |
| `POST /email-otp/reset-password` | `POST /reset-password` |
| `POST /sign-in/social` | `POST /sign-in/social`, returns the provider URL |
| `GET /callback/{google,github}` | same path as today, under `/api/auth` |
| `POST /sign-out` | `POST /sign-out` |

- **Passwords:** the stored format and parameters stay exactly as Better Auth writes them (scrypt,
  N 16384, r 16, p 1, NFKC, hex salt and key), so old passwords work here and new ones work in the
  old API if we must go back. The proof is the existing test data written by Better Auth itself.
  Length stays 8 to 128. An unknown email costs the same hashing time as a wrong password.
- **Sessions:** a random id in an `HttpOnly` cookie; the database keeps only its SHA-256 hash, with
  the user id. Seven days, extended when more than a day old, as now. A new id is issued at sign-in.
  Resetting a password ends all of that user's sessions. New table `UserSession`; everyone signs in
  once more after release 1.
- **Codes:** six digits from a secure generator, five minutes, single use, three attempts, stored
  hashed in a new table `EmailCode`. Attempts are counted in the database, so more servers do not
  mean more guesses. Asking for a code never reveals whether an account exists.
- **Social sign-in:** state and PKCE, tied to the browser by a short-lived cookie. Redirect targets
  must belong to a trusted origin. A social account is linked to an existing user only when the
  provider says the email is verified. If that user's own email was never verified, their old
  password and links are removed first, so nobody can prepare an account for someone else.
- **Same origin:** in production the browser talks only to the web's domain, and Next.js forwards
  `/api/*` to the API (`INTERNAL_API_URL`). This stays, because the server-rendered pages need the
  cookie. So the cookie belongs to the web's domain, with `Secure` and `SameSite=Lax`, and the
  registered callback and webhook hosts do not change. Every request that changes data and carries
  a cookie must also have an `Origin` from the trusted list.
- **Roles and bans:** `role`, `banned` and `banExpires` keep their meaning, and a ban takes effect at
  once. Better Auth's admin endpoints are not used by the web and are not rebuilt.
- **Rate limit:** `governor` limits auth endpoints and `email-exists` per client address: 10
  requests, refilled 5 every 2 minutes, as Arcjet does now. `GET /session` is not limited. The web
  forwards the visitor's address in a header signed with a secret both servers share, because the
  API otherwise sees the web server's address; without a valid signature the API uses the
  connection's own address. Memory is per server, so the owner also turns on Vercel's firewall rate-limit rule and bot
  protection, which replace Arcjet **(proposed)**.

- **Unknown emails:** signing in with a code never creates an account; Better Auth did, but no screen
  uses it.

Environment variables: the `ARCJET_*` ones and `BETTER_AUTH_SECRET` go away, and
`PROXY_SHARED_SECRET` is new in both projects. The rest keep their names.

## API types for web and mobile

- `utoipa` builds the OpenAPI document from the Rust types. `openapi.json` is committed, and a check
  fails when it differs from the code.
- `packages/api-client` generates types from it with `openapi-typescript` and calls the API with
  `openapi-fetch`. `createApiClient({ baseUrl, fetch, getHeaders, credentials })` throws `ApiError`
  (`status`, `code`, `detail`). It uses no React, DOM, Next.js or Node API, so it runs in a browser, a
  Next.js server and React Native. It replaces the web's `api-client.ts`, `api.ts` and
  `server-api-client.ts`.
- `credentials` is an option because a browser needs `include`, while a mobile app sends the stored
  cookie itself. Trusted origins are a list in settings, so the mobile app scheme is one more entry.
- This refactor is the cheap moment to break the API. Once a mobile app is published, `/api/v1`
  changes must be backward compatible.
- UI components are not shared between web and mobile.

## HTTP contract

Rules for `/api/v1`, except the webhook:

- Errors are `application/problem+json`: `{ type, title, status, detail, code }`. Codes are stable
  `UPPER_SNAKE_CASE` strings, listed as an enum in the OpenAPI document, for example `COURSE_NOT_FOUND`.
- `400` malformed or unprocessable input, `401` no session, `403` not allowed, `404` not found,
  `409` conflict, `429` rate limited, `503` a provider is down, `500` anything else without detail.
- Success returns the resource itself, not `{ status, message }`. Create returns `201` with the
  resource, updates return `200` with the resource, and actions with nothing to return give `204`.
- Response names are clean: `chapters` (was `chapter`), `lessons`, `completed: boolean` on a lesson
  (was the `lessonProgess` array), `course` (was `Course`).
- `GET /admin/dashboard/stats` returns `signups`, `customers`, `courses`, `lessons` (was `total…`).
  `GET /admin/users` returns `phoneNumber` and `phoneVerified` on the user (was inside `profile`).
  `dateOfBirth` is a plain date, `2000-12-31`.
- `GET /enrollments` returns the courses of the public list, each with `totalLessons` and
  `completedLessons`.
- Unknown body fields are rejected. An unknown `locale` still falls back to English.
- The published-course list no longer returns the long description.

Endpoints. Rows not listed keep their method and path:

| Now | New |
|---|---|
| `POST /courses/enroll` | `POST /enrollments` with `{ courseId, locale }`, returns `{ status: "active" }` or `{ status: "pending", checkoutUrl }` |
| `POST /courses/checkout/confirm` | `POST /enrollments/confirm` with `{ sessionId }`, `204` |
| `GET /courses/enrolled` | `GET /enrollments` |
| `GET /courses/:courseId/is-enrolled` | `GET /enrollments/courses/:courseId`, returns `{ enrolled }` |
| `GET /courses/lessons/:lessonId` | `GET /lessons/:lessonId` |
| `POST /courses/lesson/complete` | `PUT /lessons/:lessonId/completion`, `204` |
| `POST /admin/chapters/reorder` | `PUT /admin/courses/:courseId/chapters/order` with `{ items }`, `204` |
| `POST /admin/lessons/reorder` | `PUT /admin/chapters/:chapterId/lessons/order` with `{ items }`, `204` |
| `POST /storage/presigned` | `POST /storage/uploads` with `{ purpose, filename, contentType, size }`, returns `{ uploadUrl, key }` |
| `DELETE /storage/files` (body) | unchanged path, `204` |
| `GET /api/auth/session`, `GET /api/auth/get-session` | removed; callers use `GET /api/v1/auth/session` |
| other `/api/auth/*` (Better Auth) | `/api/v1/auth/*`, see "Authentication"; only the two OAuth callbacks stay under `/api/auth` |

The webhook keeps its path and raw-body signature check. It answers `200 { received: true }`,
`400` for a bad signature or payload, and `500` for a failure on our side. Stripe retries both of
the last two, as it does now.

## Database

Table and column names stay, including the misspelled `LessonProgess`. Rust structs use
correct names over them. Release 1 only adds to the database, so the old Fastify API still runs
against it and is the way back if release 1 fails.

**Migrations move from Drizzle to SQLx.** The first SQLx migration is the full current schema. On a
database that Drizzle already migrated, a `migrate --adopt` command first checks that all eight
Drizzle migrations are recorded, compares the live schema with the expected one, and only then marks the first
SQLx migration as applied without running it. If either check fails it changes nothing and prints the
difference. The owner runs its read-only `--check` mode against production early, in step 3. A test builds one
database each way and compares the two schemas. The Drizzle files are deleted with `backend/`.

**Money in one unit.** `Enrollment.amount` holds dollars while pending and cents once active.

The domain works in cents from release 1. Until release 2, `amount` in its old meaning stays the
source of truth, because the old API may still update pending rows while release 1 is going live.

1. Release 1 migration: add nullable `amountMinor`. The repository writes both columns and reads
   cents derived from `amount`: `Active` rows are already cents, `Pending` and `Cancelled` rows are
   dollars. No code path writes `Cancelled` today, so a read-only query checks for such rows first.
2. Release 2 migration, after release 1 is verified live: recompute `amountMinor` for every row from
   `amount` (not only nulls), set it `NOT NULL`, and make `amount` nullable. The code then uses only
   `amountMinor`.
3. Final migration, once release 2 is live: drop `amount`, and the `session` and `verification` tables
   that only Better Auth used.

`Course.price` stays in whole dollars. Converting to cents happens in one domain function.

**Indexes** **(proposed)**: add `Chapter(courseId)`, `Lesson(chapterId)` and
`Enrollment(courseId)`. PostgreSQL does not index foreign keys by itself.

## Defects fixed on the way

1. **Any signed-in user can delete any stored file.** `DELETE /storage/files` checks only for a
   session. New rules:
   - Uploads have a purpose. `avatar` is open to signed-in users: images, at most 5 MB, stored under
     `avatars/<userId>/`. An admin may pass `userId` to upload for another user. `course-media` is
     for admins, stored under `courses/`: images up to 5 MB, videos up to 5000 MB, which are today's
     UI limits.
   - Uploads stay presigned `PUT`s. The client sends `size`; the API checks the limit and signs the
     exact content length.
   - `PUT` profile accepts as `image` only null, the unchanged current value, or a key under the
     target user's `avatars/` folder. Otherwise a user could claim a course file as their picture and
     then delete it.
   - A user may delete keys under their own `avatars/` folder, or a legacy `uploads/` key that is
     their current profile image and that no course or lesson uses. Admins may delete any key.
     Existing keys keep working.
2. **The web's admin guard in `proxy.ts` does not stop signed-out visitors.** It calls
   `/api/auth/session`, which answers `200` with an error body. Admin pages and the API still check
   the role themselves, so this is a missing layer, not an open door. It will call
   `/api/v1/auth/session` and act on `401`.
3. **`POST /auth/email-exists` is outside the rate limit.** It gets the same rate limit as the
   other auth endpoints.
4. **Mixed money units**, described above.
5. **A failed API call shows a made-up course.** The web's `getIndividualCourse` returns "Fallback
   Course Title" at $99 when the API is unreachable, and the course list turns errors into an empty
   list. Both must show the existing error page instead. The admin fallbacks are removed too.

## Web: `apps/web`

- Features: `auth`, `courses`, `course-admin`, `learning`, `enrollments`, `users`, `dashboard`. Each
  may have `api/`, `components/`, `hooks/`, `lib/` and an `index.ts`.
- `features/auth` drops the `better-auth` package: its hooks call the API client, and the session is
  one TanStack Query entry that sign-in, sign-out and profile updates refresh.
- `src/app` holds routing, layouts, metadata and data loading. Forms and large components now in
  `app/**/_components`, and code in `app/data`, move into their feature.
- Import direction: `app → features → components | hooks | lib | i18n`. `components/ui` imports no
  feature. Today `lib/api.ts` and `lib/server-api-client.ts` import from features; that ends.
- A feature is imported from outside only through its `index.ts`. Features may import each other
  that way, without cycles. Server-only exports use a separate `server.ts` entry with
  `import "server-only"`, so they do not leak into client bundles.
- Form schemas stay in the feature, in Zod. Enums come from the generated API types, and a test
  compares the form limits with those in `openapi.json`.
- Error messages come from `code` through the `en` and `vi` message files, with a general fallback.
- Component files are split when they break the size rules below; behavior stays the same.
- `components/ui` (generated by shadcn) is exempt from the function-size and JSDoc rules.
- Tests that read source files to check boundaries are deleted once a lint rule covers the same
  thing. Tests of behavior stay.

## Web caching

Cache Components and Partial Prefetching are turned on in this refactor (owner's decision), as the
last web step, after the restructured web passes every suite. TanStack Query stays for data in the
browser.

- **Cached for everyone:** the home page, the published-course list and public course pages, per
  locale. They use an API client that never reads cookies or headers, so personal data cannot enter
  the shared cache.
- **Never in a shared cache:** session, enrollment state, progress, lessons, profile, dashboard and
  admin data. On a public page these parts load inside `<Suspense>`. A test signs in as two users
  and checks that neither sees the other's data.
- Cached reads are tagged `courses` and `course:<slug>` and have a lifetime of at most 5 minutes
  **(proposed)**. After an admin changes a course, chapter, lesson or order, a Server Action checks
  the admin session and calls `updateTag`, so the change shows at once. If a slug changes, both the
  old and new tags are cleared. Changes made outside the web, such as import scripts, appear when
  the lifetime ends.
- The price charged is always read by the API at checkout, never taken from a cached page.
- A failed API call is never cached as content: cached functions throw on failure.
- The locale comes from the route, not from request headers. `<html>` moves into the `[locale]`
  layout, because today's root layout reads headers and would make every page dynamic. `next-intl`
  is upgraded, and its support for this setup is proven on one page before the rest follow.
- On Vercel, in-memory cache entries usually do not survive between requests; the prerendered page
  does. `use cache: remote` can add platform fees, so it is used only if the owner agrees.
- `next build` now reads public courses, so the API is deployed first, and CI builds web against a
  seeded test API.
- Partial Prefetching follows once the Cache Components build passes. The matching Next.js skills
  guide both steps.

## Rules and checks

Written first, before any feature code (owner's request).

`AGENTS.md` is a short overview, about 40 lines (owner's request): what the repository is, a map of the folders,
the commands to run before finishing, git rules, and a link to `docs/engineering-guide.md`.
`CLAUDE.md` contains only `@AGENTS.md`. The guide holds the rules; each ends with the check that
enforces it, or `[review]`, and a test verifies that every named check exists. `apps/backend`,
`apps/web` and `packages` each have a few local rules in their own `AGENTS.md`. `AGENTS.md` and the
guide together stay under 250 lines.

| Concern | Rust | TypeScript |
|---|---|---|
| Format | `rustfmt` | Biome, one root config: 2 spaces, 100 columns, double quotes |
| Lint | Clippy `pedantic` plus chosen strict rules, all denied; `unsafe` forbidden | Biome, every enabled rule an error: no `any`, no `!`, no floating promises, no `console` in `src`, no `process.env` outside settings |
| Types | compiler | `tsc` with `strict`, `noUncheckedIndexedAccess`, `exactOptionalPropertyTypes` and the other strict flags; TypeScript 7.1 or later |
| Size | functions at most 50 statements (repo-checks, with ast-grep), cognitive complexity 10, nesting 4, 6 parameters, one `bool` parameter | 50 statements, 80 lines in `.tsx`, complexity 10, 4 parameters |
| Magic numbers | in `domain` and `application`, every number except 0, 1 and 2 has a named constant; review elsewhere | review |
| Use cases | every use case file holds a struct with an `execute` method | |
| Layers | crate boundaries, architecture test | dependency-cruiser: features, packages, no cycles, no test code in products |
| Unused code | compiler, and Cargo's `unused_dependencies` lint | Knip |
| Dependencies | `cargo-deny`: licences, known vulnerabilities, sources | exact versions, one version per package |
| Documentation | doc comment on every public item, fields included; `# Errors` section when it returns `Result` | JSDoc on exported functions and classes of `packages/*` and of the web's `lib/` and `hooks/` |
| Commented-out code | rejected | rejected |
| Settings | every field of the settings has a line in `.env.example` | the same for every variable the web reads |
| Files | none over 2 MB; Dockerfiles checked by Hadolint | |
| Escape hatches | `#[allow]` and `#[expect]` rejected | `biome-ignore`, `@ts-ignore`, `@ts-nocheck`, `as any` rejected |
| Secrets | gitleaks for both | |

These limits follow the owner's uv template and ViPharmInd: docstrings (`D`), complexity (`C901`),
function size (`PLR0915`), magic numbers (`PLR2004`) and boolean parameters (`FBT`). Coverage of
`domain` and `application` is at least 80%, enforced once they hold code.

Clippy pedantic lints that only add noise may be switched off once, in the root `Cargo.toml`, each
with its reason. That is the only place.

Old web code that breaks a new rule goes on a list of exact files per rule. New files are always
checked, a test fails when a listed file no longer breaks its rule, and the list is empty at the end.
`backend/` is excluded, because it will be deleted. Each boundary rule has a test with a bad example.

Naming in TypeScript: kebab-case files, PascalCase for component files. Rust follows its own standard.

**Hooks (Lefthook).** Pre-commit: formatters and Biome on staged files, gitleaks, dependency-cruiser.
Commit message: Conventional Commits. Pre-push: Clippy, type checks and unit tests.

**One command:** `npm run verify` runs every static check and unit test for both languages.

**CI (GitHub Actions)** on every push: `verify`, API integration tests with a
PostgreSQL service, browser E2E, the API container build, and gitleaks. No real provider secrets.
Bruno suites that need Stripe and S3 test keys stay local. One person works here, so there are no pull requests.

**Skills** stay in `.agents/skills` with links in `.claude/skills`. When a skill and the guide
disagree, the guide wins. Two project skills are written once the structure is real **(proposed)**:
`new-api-use-case` and `new-web-feature`.

## Dependency upgrades

- Web, Bruno and packages move to the latest stable versions; major updates are separate commits
  after reading their notes. Work done so far on this branch stays. The old API's packages are not
  upgraded further.
- `@types/node` follows Node 24. React moves to 19.3. If the newest version of a package does not work with another,
  use the newest that does and record why in the guide.
- Versions are exact. Updates are done by hand, without Dependabot.

## Tests

- **Rust unit tests** cover every use case and domain rule with hand-written fakes. Coverage of `domain`
  and `application` is at least 80%, enforced with `cargo-llvm-cov`.
- **Rust integration tests** run repositories and routes against real PostgreSQL, one database per
  test. Every behaviour covered by today's API unit and integration tests has a Rust test, and a
  table in `docs/testing/` maps old to new. Adapters for Stripe, OAuth, S3 and email are tested
  against a local fake server.
- **Browser E2E and Bruno** test the running API from outside. They are what shows the Rust API does
  what the old one did, so their expected results change only where this document changes the contract.
- Fixtures for them move to `packages/test-support` in TypeScript and write rows with plain SQL. They
  share no code with the API, so they cannot hide its mistakes. Bruno tooling that imports API code
  today uses HTTP or these fixtures instead.
- Jest stays the only TypeScript test runner, with `@swc/jest`.

## Operations

- Import scripts (`import-courses`, `apply-course-translations`) become Rust binaries of the API
  workspace that reuse its use cases and adapters. `prepare-youtube-sample-courses.mjs` only downloads sample
  data and stays a Node script beside them.
- `import-courses` replaces a course by deleting it, which would also delete its enrollments and
  progress. The Rust version refuses to replace a course that has any enrollment.
- The server reads `PORT`, listens on `0.0.0.0`, stops cleanly on `SIGTERM`, and has `/health`.
- The database connection must work with Neon's pooler.
- `docker-compose.yml` starts PostgreSQL and the API for local work. `npm run dev` starts the web and
  the API with reload.
- The current `mock-*` settings are allowed only in development and tests. In production every
  provider setting is required. Before release 1 the owner checks that the live project has each one.

## Payments

These cases are unclear or wrong today:

- **The price changes between two checkouts.** Today the first checkout can be paid and then refused.
  New rule: the price shown at checkout is honoured. Activation trusts the amount in the event Stripe
  signed for a checkout we created, for the same user, course and enrollment, and records it.
- **A learner pays twice**, for example in two tabs. A new nullable column `Enrollment.checkoutId`
  records which checkout gave access. A second paid checkout changes nothing and is logged as an
  error with its Stripe ids, for the owner to refund by hand.
- **A free course** (price 0) can never be activated today. It is activated directly, without Stripe.
- **A paid event that still cannot be applied** (its enrollment or course was deleted) answers `200`, so
  Stripe stops retrying, and is logged as an error with the Stripe ids for the owner to refund by
  hand. Only a failure that may pass answers with a server error: `503` while the database is down,
  else `500`.
- **A slow bank payment** (`checkout.session.async_payment_succeeded`) gives access too. The owner adds
  this event to the webhook in Stripe.
- **A cancelled course** is not opened again by its old payment. Buying it again starts a new checkout.

## Delivery

One plan, in this order. After every step the repository builds and `verify` passes.

1. **Rules first:** `AGENTS.md`, the guide, linters, layer checks, hooks and CI, with the Rust
   toolchain and an empty, layered API workspace.
2. Finish the web upgrades and TypeScript 7; move `frontend/` to `apps/web`.
3. API foundation: settings, errors, migrations, container, `/health`. It ends with a preview
   deployment on Vercel that the owner approves, so a hosting problem shows up early.
   If a container does not work there, work on hosting stops and the owner chooses the next host.
4. Authentication.
5. Courses, learning, profiles, storage and dashboard.
6. Enrollments and payments.
7. `api-client`; web, Bruno and E2E switch to the new API; then delete `backend/`.
8. Web refactor, then Cache Components, then Partial Prefetching.
9. Final documentation, all suites, a security review of sign-in and payments, release 1, then
   release 2.

Work happens on `refactor/monorepo`. The agent commits there; pushing and merging
wait for the owner's word. The agent never touches production: the owner runs or explicitly
approves each backup, migration and deploy. Release 2 starts only after the owner confirms release 1
is healthy.

### Release

API and web are separate Vercel projects, so the old web may briefly call the new API. The owner
accepts breaking the contract, so there is no compatibility layer and a short interruption is
expected **(proposed)**. Order: back up the database, adopt and run the migrations, deploy the API,
deploy the web, then smoke-test sign-in, course view, checkout confirmation and lesson access. If
the API fails, redeploy the old API and the old web; the database still works with both.

Manual steps for the owner: set the Vercel root directories and the API project's container setting,
turn on the firewall rules, and copy local `.env` files.

## Done when

- `npm run verify` and CI pass with no ignore comments, no relaxed rules and an empty exception list.
- Rust integration, E2E and Bruno core pass. Payment and storage suites pass with test keys, or the
  report says they were not run.
- Existing accounts can sign in with their password and with Google or GitHub, and existing
  enrollments still open their lessons, checked on a copy of the production database or by the owner
  after release.
- `backend/`, `frontend/`, Fastify, Drizzle and Better Auth are gone from the repository.
- An empty Expo app could import `@vilearnest/api-client` without changes to it.
- The refactor counts as done after release 1. Dropping `amount` finishes in release 2.

## Left to the builder

File splits inside a feature, problem `code` names, exact trait shapes, the OpenAPI viewer, and test configuration.
