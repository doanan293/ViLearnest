# Rust API and Monorepo Refactor Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Replace the Fastify backend with a Rust API in Clean Architecture, move the web to a feature-based app on a generated API client, and enforce the repository's rules with commands.

**Architecture:** Rules and checks come first. The Rust API is then built feature by feature in `apps/backend`, one crate per layer, beside the untouched old `backend/` at the root. Bruno, then the web and E2E, switch to it, and `backend/` is deleted. Web structure and caching follow. The owner runs production steps.

**Tech Stack:** Rust 1.101 (edition 2024), Axum 0.8, Tokio, SQLx 0.9, utoipa, PostgreSQL 17, Next.js 16.5, React 19.3, TypeScript 7.1+, TanStack Query, Jest 30, Playwright, Bruno, Clippy, Biome, dependency-cruiser, Knip, cargo-deny, Lefthook, gitleaks.

**Spec:** `docs/superpowers/specs/2026-12-30-monorepo-clean-architecture-design.md`. Read it with this plan. It holds the layer table, library table, endpoint tables, use-case list, auth rules and rule table that tasks refer to.

## Global Constraints

- `backend/.env` points at the live Neon database. Never run a server, script, migration or test with it. Use `postgres://postgres:local@localhost:5440/vilearnest_test` (container `vilearnest-test-db`) as `DATABASE_URL` and `TEST_DATABASE_URL`.
- Never print, commit or copy values from `.env` files.
- Never touch production: no deploy, migration, `vercel --prod` or live provider call. Those are owner steps.
- Work on `refactor/monorepo`. Commit after each task with a Conventional Commit subject. Do not push or open a pull request until the owner says so.
- `/api/v1/webhooks/stripe`, `/api/auth/callback/google`, `/api/auth/callback/github`, the stored password format, and existing table and column names do not change. Release 1 only adds to the database.
- No `#[allow]`, `#[expect]`, `biome-ignore`, `@ts-ignore`, `@ts-nocheck` or `as any`. `@ts-expect-error` only in tests. No rule is relaxed to make code pass.
- A new library needs 5,000 GitHub stars or 100,000 weekly downloads, a release in the last 12 months (or over 1,000,000 weekly downloads and no open advisory), and a compatible licence.
- Locales are exactly `en` and `vi`; an unknown locale means `en`.
- `Course.price` is whole dollars. All other money in the domain is integer cents, `amount_minor`.
- Upload limits: images 5 MB (`5 * 1024 * 1024`), course videos 5000 MB (`5000 * 1024 * 1024`).
- npm versions are exact; `@types/node` stays on major 24. `Cargo.lock` is committed.
- One web app, one mobile app later, one backend: `apps/{web,mobile,backend}`. The backend is a monolith; a feature is a module, never a service of its own.
- `backend/` (the old one, at the root) changes only where the tests need it, until Task 14 deletes it.

Crates are `backend-domain`, `backend-application`, `backend-infra`, `backend-http`; paths like `domain/src/x.rs` below are under `apps/backend/crates/`. Ports are `#[async_trait]` traits, `Send + Sync`, held as `Arc<dyn Port>`. Every use case is a struct with `new(ports…)` and `async fn execute(&self, …)`. Ids are newtypes over `String` (`UserId`, `CourseId`, `ChapterId`, `LessonId`, `EnrollmentId`). Times are `time::OffsetDateTime`; database timestamps have no zone and hold UTC.

"All suites" means: `npm run verify`, Rust integration tests, E2E and Bruno `core`. Suites that share a database run one after another; the rest run at the same time in at most two waves.

## Already done on this branch

Baseline and safety tests; dependencies declared per workspace; Jest through SWC; API-side and small web upgrades; one Biome format (`c0fb117`); Rust toolchain, linker, `cargo-nextest`, `cargo-deny` and `cargo-llvm-cov` on this machine. Uncommitted and kept: strict web `tsconfig` with its fixes, `packages/tsconfig`, the Cargo workspace with `/health`, and the failing tests in `packages/repo-checks/tests`. A git stash holds the remaining web upgrades.

## Review Focus

1. A learner pays twice for one course, in two tabs: access is given once, and the second payment is logged as an error with its Stripe ids so the owner can refund it. Test owner: Task 9.
2. A file name with spaces, Vietnamese letters, slashes or `..` gives a safe storage key and still uploads. Test owner: Task 8.
3. A proxy or outage returning an HTML error page becomes a normal error message, not a JSON parse crash. Test owner: Task 11.
4. A session that expires while a form is open: saving shows the translated "sign in again" message and keeps what was typed. Test owner: Task 13.
5. The API being down while a cached public page refreshes: visitors keep the last good page or see the error page, never an empty list or a made-up course. Test owner: Task 17.

---

### Task 1: Rules, hooks and CI

**Files:**
- Create: `packages/repo-checks/src/{source-rules,manifest-rules,import-rules,guide-rules,legacy-rules,run}.mjs`, `packages/repo-checks/legacy-imports.json`, `docs/engineering-guide.md`, `CLAUDE.md`, `{apps/backend,frontend,packages}/{AGENTS,CLAUDE}.md`, `knip.json`, `lefthook.yml`, `commitlint.config.mjs`, `.gitleaks.toml`, `.github/{workflows/ci.yml,pull_request_template.md,CONTRIBUTING.md,dependabot.yml}`
- Modify: `AGENTS.md`, `biome.json`, root `package.json`, `README.md`
- Test: `packages/repo-checks/tests/*.test.mjs` (written, failing)

**Interfaces:**
- Produces: `npm run verify`; `checkSource(files: { path, text }[])`, `checkCrates(crates)`, `checkVersions(manifests)`, `checkGuide({ agents, guide })`, each returning a list of violations; `findImportViolations(root, folders): Promise<{ rule, from, to }[]>`; `compareWithLegacy(found: string[], listed: string[]): string[]`.

- [ ] **Step 1:** Implement the five modules until `npm test --workspace=@vilearnest/repo-checks` passes. Crate rules: `domain` may use only `async-trait`, `secrecy`, `serde_json`, `thiserror`, `time`, `url`, `uuid`; `application` those plus `backend-domain`; `infra` never `axum`, `backend-application` or `backend-http`; `http` never `sqlx`, `reqwest`, `aws-*` or `lettre`; every crate inherits the workspace lints. Source rules also cover: a use case file without a struct and `execute`; a number other than 0, 1 and 2 outside a `const` in `domain` and `application` (tests, attributes, strings and comments left out); an exported function or class in `packages/*/src` or the web's `lib/` and `hooks/` without JSDoc; commented-out code; a variable missing from `.env.example`; a file over 2 MB. Import rules use dependency-cruiser with `tsPreCompilationDeps`.
- [ ] **Step 2:** Three lists hold today's violations in `frontend/` and `bruno/`: `biome.json` overrides at level `warn` (one rule, exact files) and `packages/repo-checks/legacy-imports.json` (forbidden import, both files) and `legacy-jsdoc.json` (files). Limits: 50 statements per function (`statement-rules.mjs` for Rust, Biome for TypeScript); in `clippy.toml`: complexity 10, nesting 4, 6 parameters, one `bool` parameter; in `biome.json`: 80 lines in `.tsx`, complexity 10, 4 parameters. `run.mjs` fails on a new violation and on an entry that is no longer needed. `backend/` is excluded from every check.
- [ ] **Step 3:** Write `AGENTS.md` (about 40 lines: what the repository is, folder map, commands, git rules, link to the guide) and `docs/engineering-guide.md` (reuse before writing; layers; classes and ports; errors; settings; SQL; web features; naming; tests; security). Every rule ends with `[check]` or `[review]`; together at most 250 lines. Each `CLAUDE.md` is only `@AGENTS.md`.
- [ ] **Step 4:** `lefthook.yml`: pre-commit runs Biome and `rustfmt --check` on staged files, `gitleaks git --pre-commit --staged`, Hadolint on Dockerfiles, and import rules; commit-msg runs commitlint; pre-push runs Clippy, type checks and unit tests. `prepare` installs it. Prove that a commit with subject `bad message`, a staged fake private key, and a badly formatted Rust file are each refused.
- [ ] **Step 5:** `npm run verify` runs in parallel: Biome, repo-checks, Knip, type checks, Jest unit tests, and one Rust job (`cargo fmt --check`, Clippy with `-D warnings`, `cargo nextest run`, `cargo deny check`). Expected: exit 0.
- [ ] **Step 6:** Prove the rules catch mistakes: add, one at a time, `sqlx` to `domain`, an `unwrap()` in `http`, a public function without a doc comment, a function that is too complex, an unnamed number in `domain`, a deep feature import and an `any` in the web; `npm run verify` fails each time and names the file. Remove them.
- [ ] **Step 7:** `ci.yml` on pull requests and `main`: `verify`; `integration` and `e2e` with a `postgres:17` service; `secret-scan`. Dummy provider values only. It first runs when the owner allows a push.
- [ ] **Step 8:** Commit in parts: strict web types, Rust workspace, then `build: enforce repository rules with checks, hooks and CI`.

### Task 2: Web upgrades and TypeScript 7

**Files:**
- Modify: `frontend/package.json`, `frontend/src/components/ui/chart.tsx`, `LoginForm.tsx`, `Uploader.tsx`, `chart-area-interactive.tsx`; every `tsconfig`
- Create: `frontend/src/components/ui/github-icon.tsx`

- [ ] **Step 1:** Finish the stashed majors, one commit per group: `react-dropzone` 20, `recharts` 3, `@hookform/resolvers` 7, `lucide-react` 1, then the small ones. The GitHub icon keeps its current outline. Unit tests pass after each group.
- [ ] **Step 2:** Compare screenshots with the baseline in `shots/base`: dashboard chart, upload field, login, user list, in both languages and themes. Expected: no unintended difference.
- [ ] **Step 3:** TypeScript 7.1 or later for web, Bruno and packages. `backend/` keeps 5.9.3; record that exception in the version check until Task 14. All type checks, `next build` and E2E pass. Commit `build: move to TypeScript 7`.

### Task 3: Move the web to `apps/web`

- [ ] **Step 1:** `git mv frontend apps/web`; package name `@vilearnest/web`. Update workspaces, scripts, `.gitignore`, `.vercelignore`, repo-checks paths, CI, Bruno, README and Playwright paths. The commit holds only the move and path fixes.
- [ ] **Step 2:** `git grep -nE "(^|[^a-z])frontend/"` finds only history documents. All suites pass. Commit `refactor: move the web app to apps/web`.

### Task 4: API foundation and hosting

**Files:**
- Create: `domain/src/{lib,error,locale,actor}.rs`, `infra/src/postgres/{mod,migrator}.rs`, `http/src/{settings,container,problem,router}.rs`, `http/src/extract/json.rs`, `http/src/bin/migrate.rs`, `apps/backend/migrations/0001_baseline.sql`, `apps/backend/expected-schema.txt`, `apps/backend/Dockerfile`, `apps/backend/.env.example`, `docker-compose.yml`
- Test: unit tests beside the code, `infra/tests/migrator.rs`, `http/tests/{problem,health}.rs`

**Interfaces:**
- Produces:
  - `struct AppError { kind: ErrorKind, code: &'static str, detail: String }`, `enum ErrorKind { InvalidInput, Unauthenticated, Forbidden, NotFound, Conflict, RateLimited, Unavailable, Internal }`, one constructor per kind `(code, detail)`; use cases return `Result<T, AppError>`
  - `struct Actor { user_id: UserId, role: Role }`, `enum Role { User, Admin }`, `Actor::require_admin(&self) -> Result<(), AppError>` with `ADMIN_REQUIRED`
  - `enum Locale { En, Vi }`, `Locale::parse(Option<&str>) -> Locale`; `struct LocalizedText { en: Option<String>, vi: Option<String> }`, `pick(&self, Locale) -> Option<&str>`
  - ports `Clock { now }` and `IdGenerator { new_id }`
  - `Settings::from_env() -> Result<Settings, SettingsError>`; `Container::build(settings: &Settings) -> Result<Container, StartError>`, and `Container::with(adapters: Adapters)` for tests; `router(container: Container) -> Router`
  - `ValidJson<T>` extractor: rejects unknown fields and failed validation as `VALIDATION_ERROR`

- [ ] **Step 1:** Failing tests. Settings: in production each required variable, when missing, stops the start and is named, without any value; `Debug` output of `Settings` hides secrets; `NEXT_PUBLIC_S3_BUCKET_NAME_IMAGES`, then `AWS_BUCKET_NAME`, sets the bucket; trusted origins contain `FRONTEND_URL`. Problems: each kind maps to 400, 401, 403, 404, 409, 429, 503, 500 as `application/problem+json` with its `code`; an internal error hides its cause; an unknown route is 404 `ROUTE_NOT_FOUND`. Locale: port `localize.test.ts`, including the empty TipTap document.
- [ ] **Step 2:** Implement. Pool settings work with Neon's transaction pooler (`statement_cache_capacity(0)` when the host contains `-pooler`).
- [ ] **Step 3:** Baseline migration: dump the schema of a database built by the eight Drizzle files, including the `updatedAt` triggers. Failing tests, then `migrate` with modes `run`, `--check` (read-only) and `--adopt`: a Drizzle-built and a SQLx-built database have the same fingerprint (columns, defaults, indexes, constraints, enums, triggers); `--adopt` refuses when a Drizzle migration is missing or a column differs, prints the difference and changes nothing; adopting twice is harmless.
- [ ] **Step 4:** Migration `0002`: tables `UserSession` (`idHash` primary key, `userId`, `createdAt`, `expiresAt`) and `EmailCode` (`email` and `purpose` as primary key, `codeHash`, `attempts`, `expiresAt`); nullable `Enrollment.amountMinor` and `Enrollment.checkoutId`; indexes on `Chapter(courseId)`, `Lesson(chapterId)`, `Enrollment(courseId)`. Test: existing rows survive unchanged, and `backend/`'s integration suite still passes on this schema.
- [ ] **Step 5:** `cargo sqlx prepare --check` joins `verify`. Dockerfile: multi-stage, pinned images, non-root user, built from the repository root; `hadolint` and an image build join CI. The container answers `/health` locally and stops within 10 seconds of `SIGTERM`.
- [ ] **Step 6:** `npm run verify` passes. Commit `feat(api): add the Rust API foundation`.
- [ ] **Step 7 (owner):** approve a Vercel preview of the container, and run `migrate --check` against production with a read-only connection. Later tasks continue meanwhile. If the preview cannot work, stop hosting work and ask for another host.

### Task 5: Accounts: passwords, codes and sessions

**Files:**
- Create: `domain/src/accounts/{mod,user,email,password,code,session,ports,errors}.rs`, `application/src/accounts/{sign_up,send_code,verify_email,sign_in_with_password,sign_in_with_code,reset_password,sign_out,get_session,check_email_exists}.rs`, `infra/src/postgres/{user_repository,code_repository,session_repository}.rs`, `infra/src/security/{scrypt_hasher,random}.rs`, `infra/src/email/smtp_sender.rs`
- Test: `application/tests/accounts.rs` with `application/tests/fakes/`, `infra/tests/{accounts,scrypt,smtp}.rs`

**Interfaces:**
- Produces:
  - `Email::parse(&str) -> Result<Email, AppError>` (trims, lowercases); `Password::parse(String)` (8 to 128 characters)
  - `PasswordHasher { hash(&Password) -> String; verify(&Password, &str) -> bool }`, run off the async threads
  - `UserRepository { find_by_email, find_by_id, create_with_password, mark_email_verified, set_password, link_social }`
  - `CodeRepository { save(email, purpose, code_hash, expires_at), take_attempt(email, purpose) -> Option<StoredCode>, consume(email, purpose) -> bool }`
  - `SessionRepository { create, find(id_hash) -> Option<Session>, extend, delete, delete_all_for(user_id) }`; `EmailSender { send(to, EmailMessage) }`
  - `enum CodePurpose { VerifyEmail, SignIn, ResetPassword }`; `struct NewSession { token: SecretString, expires_at }`

- [ ] **Step 1:** Failing hasher tests: the password rows Better Auth wrote (fixtures in `backend/tests/integration/auth-compatibility.test.ts`) verify; a wrong password does not; a password typed in composed and decomposed Unicode is the same; a hash made here verifies in Better Auth (run once with Node, result stored as a fixture).
- [ ] **Step 2:** Failing use-case tests: codes are six digits, last five minutes, work once and stop after three wrong tries; a new code replaces the old one; a code for one purpose fails for another; an unknown email gets the same answer as a known one from `SendCode`, and no email is sent for `SignIn` or `ResetPassword`; an unknown email still runs one hash in `SignInWithPassword`; an unverified user is refused with `EMAIL_NOT_VERIFIED`; a banned user is refused until `banExpires`; resetting a password deletes every session; a session is extended only when older than one day, and an expired one is refused.
- [ ] **Step 3:** Failing repository tests: ten parallel wrong guesses use exactly three attempts; two parallel uses of one code succeed once; the token itself is nowhere in the database.
- [ ] **Step 4:** Implement. Emails keep today's subjects and text. In development, and for `@example.com`, the message is logged instead of sent; production never logs a code.
- [ ] **Step 5:** `npm run verify` and integration pass. Commit `feat(api): add accounts with passwords, codes and sessions`.

### Task 6: Accounts over HTTP and social sign-in

**Files:**
- Create: `application/src/accounts/{start_social_sign_in,finish_social_sign_in}.rs`, `infra/src/oauth/{google,github}.rs`, `http/src/routes/accounts.rs`, `http/src/{session,origin,rate_limit,client_address}.rs`
- Test: `http/tests/{accounts,social,origin,rate_limit}.rs`

**Interfaces:**
- Consumes: Task 5 use cases.
- Produces: extractors `CurrentActor(Actor)` (401 `SESSION_REQUIRED`) and `MaybeActor(Option<Actor>)`; `SocialProvider { authorize_url(state, pkce) -> Url; fetch_identity(code, verifier) -> SocialIdentity }`; `struct SocialIdentity { provider, account_id, email, email_verified, name, image }`; `rate_limited()` router layer; the endpoints in the spec's "Authentication" table and `GET /api/v1/auth/session` returning `{ user: { id, name, email, image, role } }`.

- [ ] **Step 1:** Failing tests. Cookie: `HttpOnly`, `Path=/`, `SameSite=Lax`, and `Secure` in production; a new id at every sign-in; sign-out ends the session in the database. Origin: a `POST` with a cookie and a foreign or missing `Origin` is 403 `ORIGIN_NOT_ALLOWED`; the webhook is exempt. Rate limit: the eleventh auth request from one address is 429; `GET /auth/session` is never limited; the forwarded address is used only with a valid HMAC made with `PROXY_SHARED_SECRET` over address and time, at most 60 seconds old.
- [ ] **Step 2:** Failing social tests with a local fake provider: wrong or reused `state` is refused; the state belongs to the browser that started; a return address outside the trusted origins is refused; a new verified email creates a user; an unverified email never links; linking to a user whose own email was unverified removes the old password and links first; existing `account` rows still sign in; a denied consent returns to the login page with an error.
- [ ] **Step 3:** Implement. `axum-extra` cookies hold the token, over `SessionRepository`. (`tower-sessions` cannot keep a user id and only a hashed id.)
- [ ] **Step 4:** `npm run verify` and integration pass. Commit `feat(api): serve sign-in over HTTP`.

### Task 7: Courses and learning

**Files:**
- Create: `domain/src/courses/{course,ordering,ports,errors}.rs`, `domain/src/learning/{access,ports}.rs`, one file per use case in `application/src/{courses,learning}/`, `infra/src/postgres/{course,progress,enrollment_reader}.rs`, `http/src/routes/{courses,admin_courses,lessons}.rs`
- Test: `application/tests/{courses,learning}.rs`, `infra/tests/courses.rs`, `http/tests/{courses,admin_access}.rs`

**Interfaces:**
- Produces: ports `CourseReader`, `CourseWriter`, `LessonReader`, `ProgressRepository { complete(user_id, lesson_id) }`, `EnrollmentReader { is_active(user_id, course_id) -> bool }`; `validate_order(items: &[OrderItem], siblings: &[OrderItem]) -> Result<(), AppError>`; `CourseWriter::reorder_chapters(course_id, items)` and `reorder_lessons(chapter_id, items)`, which lock the rows.

- [ ] **Step 1:** Failing use-case tests. Port the course, learning and ordering cases of `course-service.test.ts`. Add: every admin use case refuses a `User` actor before touching a port (one table test over all of them); a lesson of a course without an active enrollment is 403 `NOT_ENROLLED`; updating one language keeps the other; a used slug is 409 `COURSE_SLUG_TAKEN`; a missing item is 404; public results contain only `Published` courses and no `videoKey`, `stripePriceId` or `userId`; an order with position 0, duplicate ids or an empty list is refused.
- [ ] **Step 2:** Failing repository tests: port `course-ordering`, `course-access` and `course-deletion`; items of a different course than the path are refused and change nothing; the published list does not select descriptions.
- [ ] **Step 3:** Implement, with the routes and shapes of the spec's "HTTP contract". Route tests: port `admin-access.test.ts`; unknown body fields are 400; `chapters`, `lessons` and `completed` are the names on the wire.
- [ ] **Step 4:** `npm run verify` and integration pass. Commit `feat(api): add courses and learning`.

### Task 8: Profiles, storage and dashboard

**Files:**
- Create: `domain/src/{profiles,storage,dashboard}/`, use cases in `application/src/{profiles,storage,dashboard}/`, `infra/src/postgres/{profile,dashboard,storage_usage}.rs`, `infra/src/s3.rs`, `http/src/routes/{profile,storage,admin_users,admin_dashboard}.rs`
- Test: matching files in `application/tests`, `infra/tests`, `http/tests`

**Interfaces:**
- Produces: `plan_upload(actor: &Actor, input: &UploadInput, id: &str) -> Result<UploadPlan, AppError>`; `FileStorage { sign_upload(&UploadPlan) -> Url; delete(key) }`; `StorageUsage { is_used_by_course_or_lesson(key) -> bool }`; `check_avatar(next: Option<&str>, current: Option<&str>, target: &UserId) -> Result<(), AppError>`.

- [ ] **Step 1:** Failing upload tests:
  - learner, `avatar`, `image/png`, 5 MB: key starts with `avatars/<userId>/`; one byte more is 400 `FILE_TOO_LARGE`; `video/mp4` or `image/svg+xml` is 400 `FILE_TYPE_NOT_ALLOWED`
  - learner asking for `course-media`, or for another `userId`: 403; admin with `userId`: key is under that user
  - admin `course-media`: image up to 5 MB, video up to 5000 MB, key under `courses/`
  - file name `../Ảnh bìa / 1.png` gives a key with exactly the expected folder depth, only `[a-z0-9._-]` in the last part, and the `.png` ending; two uploads of one name give different keys
- [ ] **Step 2:** Failing delete tests: a learner deletes own `avatars/<id>/x`; is refused for `avatars/<other>/x`, `avatars/<id>-evil/x`, `courses/x` and any other `uploads/` key; may delete a legacy `uploads/` key that is their current image and unused by courses; is refused when a course or lesson uses it; an admin may delete any key.
- [ ] **Step 3:** Failing profile tests: port `profile-service.test.ts`. An image may be null, the unchanged current value, or under the target user's `avatars/`; a course file key is 400 `AVATAR_NOT_ALLOWED`; an existing Google or GitHub image URL can be kept.
- [ ] **Step 4:** Implement. The profile limits, URL, phone and birth-date rules are those of `profileService.ts`. The S3 test signs with fake credentials and asserts `X-Amz-SignedHeaders` includes `content-length` and `content-type`. Enrollment stats return 30 UTC days, including days with zero.
- [ ] **Step 5:** `npm run verify` and integration pass. Commit `feat(api): add profiles, storage and dashboard`.

### Task 9: Enrollments, payments and money

**Files:**
- Create: `domain/src/enrollments/{enrollment,money,ports,errors}.rs`, `application/src/enrollments/{start_enrollment,confirm_checkout,handle_payment_event,check_enrollment,list_enrolled_courses}.rs`, `infra/src/postgres/enrollment.rs`, `infra/src/stripe/{client,webhook}.rs`, `http/src/routes/{enrollments,stripe_webhook}.rs`
- Test: `application/tests/enrollments.rs`, `infra/tests/{enrollments,stripe}.rs`, `http/tests/webhook.rs`

**Interfaces:**
- Produces:
  - `dollars_to_cents(i32) -> Result<i64, AppError>`; `stored_amount_to_cents(amount: i32, status: EnrollmentStatus) -> i64`
  - `EnrollmentRepository { find, start_pending(user_id, course_id, amount_minor) -> Enrollment, activate(&PaidCheckout) -> Activation, activate_free(user_id, course_id), list_active_courses(user_id) }`; `enum Activation { Activated, AlreadyActive, PaidTwice, Missing }`
  - `PaymentGateway { create_customer, create_checkout(&CheckoutRequest) -> Url, get_checkout(id) -> Checkout, parse_event(raw_body: &[u8], signature: &str) -> PaymentEvent }`; `enum PaymentEvent { CheckoutCompleted(Checkout), Ignored }`

- [ ] **Step 1:** Failing money tests: 99 dollars is 9900 cents; negative is refused; stored `(99, Pending)`, `(9900, Active)` and `(99, Cancelled)` all read as 9900.
- [ ] **Step 2:** Failing use-case tests. Port every payment case of `course-service.test.ts`, except that a changed price no longer refuses a paid checkout. Add: a draft, archived or unknown course is 404 `COURSE_NOT_FOUND`; an active enrollment returns `active` without calling Stripe; price 0 activates without Stripe; a price changed after checkout activates and records the amount paid; another user's checkout is 403; an unpaid one is 400 `CHECKOUT_NOT_PAID`; a provider failure is 503 `PAYMENT_UNAVAILABLE`; `PaidTwice` and `Missing` are logged as errors with the Stripe ids.
- [ ] **Step 3:** Failing repository tests: writes fill both columns, `amount` in its old meaning; reads ignore a stale `amountMinor`; two parallel activations with one checkout id give one `Activated` and one `AlreadyActive`; a second checkout id gives `PaidTwice`; an old active row without `checkoutId` gives `AlreadyActive`; port `payment-activation` and `checkout-confirmation`.
- [ ] **Step 4:** Failing Stripe tests against a local fake server: request fields and the pinned `Stripe-Version` match what the Node SDK sent (recorded once from `backend/` with a fake key); a `price_` id and inline price data both work; an idempotency key is sent; webhook signatures: valid, wrong, changed body, older than 300 seconds, and two `v1` values with one valid.
- [ ] **Step 5:** Webhook route tests: raw body is used; 200 for handled, ignored, `PaidTwice` and `Missing`; 400 for a bad signature; 500 when the database fails.
- [ ] **Step 6:** Implement. `npm run verify` and integration pass. Commit `feat(api): add enrollments and payments`.

### Task 10: OpenAPI document and import tools

**Files:**
- Create: `http/src/bin/{export_openapi,import_courses,apply_course_translations}.rs`, `apps/backend/openapi.json`, `application/src/imports/`, `docs/testing/rust-test-map.md`
- Move: `backend/scripts/{course-translations.json,prepare-youtube-sample-courses.mjs}` to `apps/backend/scripts/`

- [ ] **Step 1:** Failing tests: every route has an operation id, a success schema and its error statuses; the problem `code` is an enum listing every code used in the code; `openapi.json` equals the exported document (`cargo run --bin export_openapi -- --check`, part of `verify`). Keep `/openapi.json` and `/docs`.
- [ ] **Step 2:** Port both import tools with the cases of `import-courses.test.ts` and `apply-course-translations.test.ts`. Add: replacing a course that has any enrollment is refused and changes nothing. They read settings like the server and need `--database-host <host>` to match before writing.
- [ ] **Step 3:** `rust-test-map.md` lists every test in `backend/tests` and the Rust test that replaces it, or why none is needed. Coverage of `domain` and `application` is at least 80% and enforced. Commit `feat(api): publish the OpenAPI document and import tools`.

### Task 11: `@vilearnest/api-client`

**Files:**
- Create: `packages/api-client/{package.json,tsconfig.json,jest.config.mjs}`, `packages/api-client/src/{index,client,errors,schema.gen}.ts`, `packages/api-client/tests/client.test.ts`

**Interfaces:**
- Consumes: `apps/backend/openapi.json`.
- Produces: `createApiClient(options: { baseUrl: string; fetch?: typeof fetch; getHeaders?: () => HeadersInit | Promise<HeadersInit>; credentials?: RequestCredentials }): ApiClient`, the `openapi-fetch` client whose calls return the data or throw; `class ApiError extends Error { status: number; code: ProblemCode | "NETWORK_ERROR" | "UNKNOWN_ERROR"; detail: string }`; type names re-exported for the web (`CourseSummary`, `CourseDetail`, `CourseOutline`, `Profile`, `Session`, …).

- [ ] **Step 1:** Failing tests with a fake `fetch`: path values are URL-encoded; 204 resolves to `undefined`; a problem body becomes `ApiError` with its code; an HTML 502 page becomes `UNKNOWN_ERROR` with status 502; a rejected fetch becomes `NETWORK_ERROR`; an abort stays an abort; `credentials` and `getHeaders` are passed through.
- [ ] **Step 2:** Implement. `schema.gen.ts` is generated by `openapi-typescript`, committed, and checked for freshness in `verify`. The tsconfig has no `dom` or `node` types beyond fetch. JSDoc on every export.
- [ ] **Step 3:** `npm run verify` passes. Commit `feat: add the generated API client`.

### Task 12: Bruno and fixtures on the Rust API

**Files:**
- Create: `packages/test-support/src/{index,database,rows,password,product-fixtures,cli}.ts` and tests
- Modify: `bruno/**/*.bru`, `bruno/tooling/**`, `bruno/tests/**`, `bruno/coverage/inventory.json`, `docs/testing/bruno-business-coverage.md`

**Interfaces:**
- Produces: `setupProductFixtures(scope: string)`, `cleanupProductFixtures(scope: string)`, and the CLI `setup|cleanup|validate --scope <uuid>` with the output of today's `e2e-fixtures.ts`. Rows are written with `postgres` and plain SQL; passwords with `node:crypto`. It refuses a database whose name does not contain `test`.

- [ ] **Step 1:** Move the fixtures and their tests. Bruno tooling no longer imports `backend/`: payment runs send signed webhook events over HTTP, and the coverage check reads `openapi.json`.
- [ ] **Step 2:** Update requests, assertions and inventory for the new paths, statuses and problem codes. Add: learner denied `course-media`; learner denied deleting a course file; profile image set to a course key refused; request with a foreign `Origin` refused.
- [ ] **Step 3:** Bruno `core` passes against the Rust API. Every expected result that changed is one the spec changes; list them in the commit message. Commit `test: run the Bruno suites against the Rust API`.

### Task 13: Web uses the API client

**Files:**
- Create in `apps/web/src/lib`: `api/browser.ts`, `api/server.ts`, `api/public-server.ts`, `api/error-message.ts`
- Modify: `features/auth/**`, every caller of the old clients, `apps/web/src/proxy.ts`, `apps/web/src/messages/{en,vi}.json`, uploader, profile and course forms
- Delete: `apps/web/src/lib/{api,api-client,server-api-client,types}.ts`, the `better-auth` and `@arcjet/*` packages, duplicate response types, fallback objects in `features/courses/api`

**Interfaces:**
- Produces: `browserApi: ApiClient`; `getServerApi(): Promise<ApiClient>` (forwards the request cookie and the signed visitor address); `publicApi: ApiClient` (never reads cookies or headers); `errorMessage(error: unknown, t: Translator): string`.

- [ ] **Step 1:** Failing tests: `errorMessage` has a translation in both languages for every problem code in the generated types (table test) and a general fallback; `proxy` redirects a signed-out visitor from `/vi/admin` to `/vi/login` and lets a signed-in one pass; a failed course request throws instead of returning a made-up course or an empty list; a 401 while saving the profile shows the sign-in message and keeps typed values; the uploader sends `purpose` and `size`, and checks the limit before asking the API; form limits equal those in `openapi.json`; `/api/*` still goes through the web's own domain, with the signed visitor address added in `proxy.ts`.
- [ ] **Step 2:** Implement. `src/lib` imports no feature. Zod form schemas move from `zodSchemas.ts` into their features. The session is one query, `["session"]`, cleared at sign-out. Use `chapters`, `lessons` and `completed` in components, query functions and optimistic updates.
- [ ] **Step 3:** E2E starts the Rust API and uses `packages/test-support`. Add: sign up, enter the emailed code and sign in; reset a password; signed-out admin redirect; avatar form validation.
- [ ] **Step 4:** All suites pass, E2E included. Commit `refactor(web): use the generated API client`.

### Task 14: Delete the old backend

- [ ] **Step 1:** Every row of `docs/testing/rust-test-map.md` is filled. Delete `backend/`, its workspace, scripts, `@arcjet/*`, `fastify`, `drizzle-*`, `better-auth`, and the TypeScript 5 exception. Point `npm run dev`, `docker-compose.yml`, `.env.example`, `.vercelignore` and README at the Rust API.
- [ ] **Step 2:** `git grep -niE "fastify|drizzle|better.auth|arcjet|backend/"` finds only history documents and notes about existing data. All suites pass. Commit `refactor!: remove the Fastify backend`.

### Task 15: Web features

**Files:**
- Move within `apps/web/src`:

| From | To |
|---|---|
| `app/[locale]/(auth)/login/_components`, forms inside the other `(auth)` pages | `features/auth/components` |
| `(public)/_components/PublicCourseCard`, `features/courses` public parts, `RenderDescription` | `features/courses` |
| `(public)/courses/[slug]/_components`, `use-enrollment-mutations` | `features/enrollments` |
| `dashboard/[slug]/**/_components`, `CourseSidebar`, `LessonItem`, progress and player hooks | `features/learning` |
| `admin/courses/**/_components`, create and delete page forms, `components/admin`, `components/file-uploader`, editor, admin course hooks and queries | `features/course-admin` |
| `admin/_components`, `app/data/admin` stats, chart and section cards | `features/dashboard` |
| Profile and admin user parts | `features/users` |

- Create: `index.ts` for each feature, and `server.ts` where a feature has server-only code

- [ ] **Step 1:** Move one feature per commit, in the table's order. Exports are named, never `export *`. Files inside a feature import each other directly. `app` keeps routes, layouts, metadata, `loading` and `error` files, and data loading.
- [ ] **Step 2:** Split files that break the 80-line or complexity rule along visible sections: `CourseStructure`, `ProfileForm`, `LoginForm`, `ProfileAvatarUploader`, `Uploader`, the course detail page, `forgot-password`, `create`. Extract hooks for state and components for markup. Text, classes and behavior stay the same.
- [ ] **Step 3:** After each feature: unit tests and dependency-cruiser pass, then remove its files from both exception lists. After the last: E2E passes and `next build` shows no client bundle larger than after Task 13 by more than 5%.
- [ ] **Step 4:** Fix the hydration error on `/admin/users` (a date formatted without a locale) with a failing test first.
- [ ] **Step 5:** Compare login, course list, course detail, lesson, profile, admin dashboard, course edit and user list with the baseline screenshots, in both languages, light and dark, at 375 and 1280 pixels wide. Expected: no unintended difference.

### Task 16: Empty the exception list

- [ ] **Step 1:** Fix what is left in both exception lists, mostly `bruno/tooling`. List each `tests/app/*-boundary.test.ts` with the check that replaces it, and delete only those that have one.
- [ ] **Step 2:** Delete `legacy-*.json`, the `warn` overrides and the code that reads them. All suites pass. Commit `refactor: apply strict rules to the whole repository`.

### Task 17: Cache Components

**REQUIRED SUB-SKILL:** `next-cache-components-adoption`. If `agent-browser` is needed, ask the owner before installing it.

**Files:**
- Modify: `apps/web/next.config.ts`, `app/layout.tsx`, `app/[locale]/layout.tsx`, `i18n/request.ts`, public pages, layouts that export `dynamic`
- Create: `apps/web/src/features/courses/api/cached-courses.ts`, `apps/web/src/features/course-admin/api/refresh-course-cache.ts`, `apps/web/tests/e2e/caching.e2e.ts`

**Interfaces:**
- Produces: `getPublishedCourses(locale: Locale)`, `getPublicCourse(slug: string, locale: Locale): Promise<{ ok: true; course: CourseDetail } | { ok: false; code: "COURSE_NOT_FOUND" }>`; Server Action `refreshCourseCache(slugs: string[]): Promise<void>`.

- [ ] **Step 1:** Prove `next-intl` on the home page first: `<html lang>` moves to the `[locale]` layout, the locale comes from the route, and the page prerenders in both languages. If the installed version cannot do this, stop and report the options to the owner.
- [ ] **Step 2:** Failing tests: cached reads use `publicApi`, tags `courses` and `course:<slug>`, and `cacheLife` with `revalidate` and `expire` of at most 300 seconds; API failure throws; a slug too long for the 256-character tag limit returns not found without calling the API; `refreshCourseCache` refuses a non-admin and calls `updateTag` for the list and each slug.
- [ ] **Step 3:** Failing E2E against a production build: an admin's title and price change shows on the public page at the next load; unpublishing gives 404; two signed-in users on one course page each see their own enrollment button and name; with the API stopped, a visited page still shows its last content or the error page.
- [ ] **Step 4:** Implement. Turn on `cacheComponents`, remove `dynamic` exports, wrap personal parts in `<Suspense>`. Every course, chapter, lesson and order mutation calls `refreshCourseCache` with the old and new slug after it succeeds. Do not use `use cache: remote`.
- [ ] **Step 5:** `next build` needs a running seeded API: `run-server.mjs` and CI start the API first. All suites pass. Commit `feat(web): cache public course pages`.

### Task 18: Partial Prefetching, project skills and documentation

**REQUIRED SUB-SKILL:** `next-partial-prefetching-adoption`.

**Files:**
- Modify: `apps/web/next.config.ts`, links that skill identifies, `README.md`, `AGENTS.md`, `docs/engineering-guide.md`, `docs/testing/*.md`
- Create: `.agents/skills/{new-api-use-case,new-web-feature}/SKILL.md` with links in `.claude/skills`, `docs/release-runbook.md`

- [ ] **Step 1:** Enable `partialPrefetching` following the skill, with its tests. All suites pass. Commit `feat(web): enable partial prefetching`.
- [ ] **Step 2:** Use superpowers:writing-skills for the two project skills. `new-api-use-case` walks through domain, port, use case, fake, SQLx adapter, container, route, OpenAPI export, client and Bruno request, pointing to `complete_lesson.rs`. `new-web-feature` points to `features/enrollments`. Both end with `npm run verify`. Try each with a fresh agent in a scratch worktree on a small made-up feature; it must pass `npm run verify` with no extra help. Discard the worktree.
- [ ] **Step 3:** `.env.example` files list every variable the API settings and web `env.ts` read, with no real values. README covers setup, layout, commands and tests.
- [ ] **Step 4:** `docs/release-runbook.md` contains Tasks 20 and 21 as exact steps, plus rollback.
- [ ] **Step 5:** Commit `docs: document the refactored repository`.

### Task 19: Final verification

- [ ] **Step 1:** Clean clone into a temporary folder, install, `npm run verify`, all suites, container build. Payment and storage Bruno suites run if the owner provides test keys; otherwise the report says they were not run.
- [ ] **Step 2:** Security review of accounts, payments, storage and the proxy header by a fresh reviewer, against the spec. Fix each confirmed finding with a failing test first.
- [ ] **Step 3:** Compare with every "Done when" line of the spec. Ask the owner for permission to push and open the pull request. CI must pass before Task 20.

### Task 20: Release 1 (owner runs or approves each step)

- [ ] **Step 1:** Owner checks by name that the live projects have every required variable, including the new `PROXY_SHARED_SECRET` in both.
- [ ] **Step 2:** On a Neon branch or copy: `migrate --adopt`, `migrate run`, then sign in with a password and with Google or GitHub, and open an enrolled lesson.
- [ ] **Step 3:** Read-only checks on production: `migrate --check`; enrollments by status (stop if `Cancelled` rows exist); duplicate `(providerId, accountId)` rows in `account`.
- [ ] **Step 4:** Set Vercel root directories and the API's container setting; turn on the firewall rate-limit rule and bot protection. Deploy previews of both and smoke-test them.
- [ ] **Step 5:** Back up the database, adopt and run the migrations, deploy the API, then the web.
- [ ] **Step 6:** Smoke-test password, code and social sign-in, course list and detail, an enrolled lesson, avatar upload, one admin edit, and Stripe webhook delivery in its dashboard.
- [ ] **Rollback:** redeploy the previous API and web. The migrations only add, and new passwords use the old format, so the database stays as it is. Users sign in again.

### Task 21: Release 2, drop old data (starts only when the owner confirms release 1 is healthy)

**Files:**
- Create: `apps/backend/migrations/{0003_amount_minor,0004_drop_old_columns}.sql`, `infra/tests/amount_minor.rs`
- Modify: `infra/src/postgres/enrollment.rs`, `domain/src/enrollments/money.rs`

- [ ] **Step 1:** Failing migration test: rows `(99, Pending, null)`, `(99, Pending, 5000)`, `(9900, Active, null)` and `(99, Cancelled, null)` all end with `amountMinor` 9900; the column becomes `NOT NULL`; `amount` becomes nullable.
- [ ] **Step 2:** Write `0003` and make the repository use only `amountMinor`. Delete `stored_amount_to_cents`. All suites pass. Commit.
- [ ] **Step 3:** Owner: back up, migrate, deploy, and check that no row has a null `amountMinor`. A checkout confirmed during the switch may fail once; Stripe's retry completes it.
- [ ] **Step 4:** After the owner confirms, `0004` drops `amount`, `session` and `verification`. Rehearse it on a copy first: it cannot be rolled back without the backup.

## Order and parallel work

Tasks 1 to 6 run in order. Tasks 7 and 8 depend on 6; 9 depends on 7. Tasks 10 to 19 run in order, except that the fixtures part of 12 may start after 5.
