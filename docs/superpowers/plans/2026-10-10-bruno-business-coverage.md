# Bruno Business Coverage Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Deliver repeatable, independently runnable Bruno business suites shared by Desktop and CLI, with meaningful coverage and regression-backed backend fixes.

**Architecture:** Each business folder owns its fixtures, actor sessions, assertions and cleanup. A gated, run-scoped helper API supports both clients; CLI selects folders and adds failure recovery. Registered-route discovery and parsed requests feed an explicit coverage inventory, while backend integration tests cover controlled Stripe responses and database invariants.

**Tech Stack:** TypeScript, Fastify, Drizzle/PostgreSQL, Better Auth, Jest, Bruno CLI 3.5.0, Node ESM scripts, Stripe test mode, S3-compatible storage.

**Spec:** `docs/superpowers/specs/2026-10-10-bruno-business-coverage-design.md` (approved by user).

## Architecture correction approved by the user

On 2026-10-10 the user required all Bruno-specific code to stay outside `backend/`. Bruno fixtures, provider probes, helper configuration/routes/server, coverage validation and tooling tests live under `bruno/tooling` and `bruno/tests`. The helper runs on loopback as a separate process using `helperUrl`; the product API never registers helper endpoints. Integration tests shared with product behavior live under `tests/integration`, with a generic database harness under `tests/helpers`. Backend retains business code, generic route observation and product unit tests. This correction supersedes earlier file locations and backend helper registration instructions in Tasks 1–12.

## Global Constraints

- Desktop and CLI execute the same ordered `.bru` requests and assertions.
- No folder reads IDs, credentials or storage objects created by another folder.
- Core execution does not require working Stripe or storage credentials.
- Target the repository's pinned Bruno CLI 3.5.0 first.
- Request count is not a target.
- Static inspection cannot establish that a scenario passed.
- Never use a broad slug prefix to delete potentially unrelated courses.
- Helpers remain explicitly enabled and token-protected, are unavailable in production, and operate only on test-owned accounts/resources.
- Unpaid completed events must not unlock content.
- Existing Active learners retain protected access to archived courses; archival is not a new revocation feature.
- Environment-blocked checks remain explicitly unverified.
- Preserve the existing deletions of `docs/testing/bruno-api-coverage.md` and `docs/performance/ux-performance-audit.md`.
- Follow repository TypeScript/Biome conventions. Do not commit secrets or runtime reports containing tokens, OTPs or signed URLs.

## Review Focus

- Stale cookie jars or actor tokens must not turn anonymous or learner requests into authenticated/admin requests (Task 3).
- Aborted runs and concurrent run IDs must never clean up another run's data; preserve recoverability after helper restart (Tasks 2, 11).
- A reorder batch with one invalid item must leave every existing position unchanged (Task 7).
- Validly signed payment metadata can still identify the wrong enrollment; do not transfer ownership or grant access (Task 9).
- An assertion failure and cleanup failure together must preserve the original test failure and identify orphaned resources (Task 11).

## Execution order and file responsibilities

This is one coordinated suite redesign, not independent product subsystems. Execute Tasks 1–12 in order. Each task has a focused verification gate and commit; do not remove the old collection until the replacement has executed successfully.

| Unit | Files and responsibility |
| --- | --- |
| Isolated DB tests | `backend/jest.integration.config.js`, `backend/tests/integration/`, `backend/tests/helpers/integrationDatabase.ts`: explicit integration database and real persistence checks |
| Fixture contracts | `backend/src/scripts/bruno/types.ts`, `fixtures.ts`, `runStore.ts`, `cleanup.ts`: validated run ownership, deterministic fixture building, durable resource ledger and cleanup |
| Helper HTTP API | Existing `bruno-desktop.routes.ts`, `brunoDesktop.ts`, `brunoAuthLifecycleRuntime.ts`, `brunoPaymentRuntime.ts`: scoped test-only operations |
| Collection | `bruno/01-system` through `bruno/08-storage`, `bruno/collection.bru`, environment: actual requests, actor choice, state transitions |
| Product regressions | Existing course service/repository, schemas/routes and frontend public course consumers: minimal fixes supported by tests |
| Coverage | `bruno/coverage/inventory.json`, `bruno/tooling/coverage.ts`, `bruno/tooling/check-coverage.ts`: inventory validation and report generation |
| Execution | `scripts/run-bruno.mjs`, `scripts/bruno-runner.mjs`, root scripts: suite selection, redacted output, cleanup and exit status |
| Documentation | `bruno/README.md`, `docs/testing/bruno-business-coverage.md`, `docs/testing/bruno-verification.md`: commands, coverage boundaries and recorded evidence |

## Task 1: Establish a baseline and isolated database regression harness

**Files:** Create `backend/jest.integration.config.js`, `backend/tests/helpers/integrationDatabase.ts`, `backend/tests/integration/database-harness.test.ts`; modify `backend/jest.config.js`, `backend/package.json`; create `docs/testing/bruno-verification.md`.

**Interfaces:** `openIntegrationDatabase(): Promise<{ db: Database; close(): Promise<void> }>` uses only `TEST_DATABASE_URL`, where `Database` is the Drizzle schema-bound database type. Integration execution sets `DATABASE_URL` from that explicit value before application imports. Regular Jest excludes `tests/integration/`; `test:integration` selects those tests and fails if configuration is absent.

- [x] Use the current branch as explicitly selected by the user, overriding the isolation checkout proposal; preserve the user's dirty files. Run `npm ci` from the committed lockfile; inspect the installed Bruno parser/script APIs before choosing imports.
- [x] Record baseline results for `npm run test`, `npm run build`, `npm run check` and the existing collection inventory. Missing credentials/services are evidence, not passing checks. Do not read secrets into tool output.
- [x] Add harness tests: delete `TEST_DATABASE_URL`, then assert `await expect(openIntegrationDatabase()).rejects.toThrow("TEST_DATABASE_URL")`; with an explicit test URL, insert/read/delete an exact test-owned row and assert a separate sentinel row remains. Verify open/close releases connections. Use a separate local test database and repository migrations, never truncate a development database.
- [x] Run `npm run test:integration --workspace=@andv-lms/backend -- --runInBand database-harness`; confirm failure before implementing the harness, then implement it and rerun to pass. Missing integration environment must fail explicitly rather than skip silently.
- [x] Commit the harness, package scripts and baseline report with `test: add isolated database regression harness`.

## Task 2: Replace shared seed/reset with owned run fixtures

**Files:** Create `backend/src/scripts/bruno/{types,fixtures,runStore,cleanup}.ts`, `backend/tests/bruno-run-store.test.ts`, `backend/tests/integration/bruno-fixtures.test.ts`; modify `backend/src/scripts/seed-bruno-api.ts`, `backend/src/scripts/brunoSeedData.ts`, `backend/src/routes/api/v1/bruno-desktop.routes.ts`, `backend/src/config/brunoDesktop.ts`, `.gitignore`, helper tests.

**Interfaces:** Define `SuiteName = "auth" | "profile" | "public-courses" | "admin-courses" | "learning-access" | "payment" | "storage"`; `RunRef = { runId: string; suite: SuiteName }`; `Actor = "admin" | "learnerA" | "learnerB"`.

Define `RunFixtures = { ref: RunRef; actors: Record<Actor, { id: string; email: string; password: string }>; ids: Record<string,string> }`. `ids` uses named resources (`publishedCourse`, `publishedSlug`, `draftCourse`, `draftSlug`, `archivedCourse`, `archivedSlug`, `activeCourse`, `activeSlug`, `activeLesson`, `pendingCourse`, `pendingSlug`, `pendingLesson`, `unenrolledCourse`, `unenrolledSlug`, `unenrolledLesson`, `chapterA`, `chapterB`, `lessonA`, `lessonB`) only where needed by that suite.

`setupRun(ref: RunRef): Promise<RunFixtures>`; `cleanupRun(ref: RunRef): Promise<{ remaining: string[] }>`; `readRun(ref: RunRef): Promise<RunFixtures>`; `recordResource(ref, resource: OwnedResource): Promise<void>`. `OwnedResource` identifies database resource IDs, storage keys or Stripe customer/session IDs, never credentials. Store fixture credentials only in server memory or generate them from local configuration; durable manifests exclude passwords/tokens.

- [x] Write fixture tests for two different run IDs, setup retry after interruption, cleanup twice, missing/foreign run rejection, and a legitimate unrelated `bruno-*` slug surviving cleanup. Assert run B's users/courses/sessions survive cleaning run A.
- [x] Run fixture tests red. Implement a transaction per setup, validated UUID run IDs, namespaced `@example.com` users and exact ownership checks. Use `.bruno-runs/` for ignored atomic-write manifests; same-run operations serialize and independent runs use independent files.
- [x] Add `POST /api/v1/bruno-desktop/runs/setup` and `/runs/cleanup` with strict `RunRef` bodies. Verify helper-disabled and production configurations do not register helper routes; invalid/missing helper token returns 403 without work.
- [x] Keep existing seed entry points temporarily for migration, but prohibit their broad deletion behavior. New folders use only run-scoped operations. Cleanup discovers database descendants through owned users/courses and validates tracked provider resources; helpers may not delete arbitrary caller-supplied IDs.
- [x] Run `npm run test --workspace=@andv-lms/backend -- --runInBand bruno-run-store bruno-desktop` and `npm run test:integration --workspace=@andv-lms/backend -- --runInBand bruno-fixtures`; verify persistence across helper restart and recovery after failed setup.
- [x] Commit with `refactor: scope Bruno fixtures and cleanup to test runs`.

## Task 3: Establish shared collection execution and explicit actors

**Files:** Modify `bruno/collection.bru`, `bruno/environments/local.bru`, `bruno/bruno.json`; create `bruno/01-system/folder.bru`, `bruno/02-auth/folder.bru`, `bruno/02-auth/00-setup.bru`, `bruno/02-auth/01-login-learner-a.bru`, `bruno/02-auth/99-cleanup.bru`, `backend/tests/bruno-collection-runtime.test.ts`.

**Interfaces:** Request variable `actor` is `anonymous | admin | learnerA | learnerB | external`. Runtime keys are `runId`, `suite`, `fixtures` and `session.<actor>`; no generic `authToken`. A folder's setup clears its runtime state, accepts a CLI-provided `runId` or generates one using an API supported by pinned Bruno, and stores returned fixture IDs. Every subsequent request identifies its actor.

- [x] Write behavioral runtime tests asserting anonymous requests have no Authorization/Cookie, learner A uses only A's credential, absent required credentials fail before HTTP, and `external` storage requests receive no LMS or helper token. Execute Bruno scripts through the installed runner/runtime rather than substring assertions.
- [x] Run tests red; implement small collection/folder scripts using verified CLI 3.5.0 APIs. Configure cookie handling explicitly and exercise a stale Desktop-style cookie jar; if bearer handling differs from assumptions, use the actual Better Auth session-cookie format consistently.
- [x] Add setup/login/cleanup as visible requests using Task 2 interfaces; keep helper token on helper requests only. Assert logged-in user ID, not merely HTTP success.
- [x] Run `npm run test --workspace=@andv-lms/backend -- --runInBand bruno-collection-runtime`; run the three new auth requests with local `bru run` from `bruno/` to verify real state propagation before building further scenarios.
- [x] Commit with `refactor: make Bruno request authentication explicit`.

## Task 4: Cover real authentication lifecycle and credential invalidation

**Files:** Populate `bruno/02-auth/` with registration, email verification, valid/wrong login, reset, OTP replay, sign-out and old-session replay requests; modify `backend/src/scripts/brunoAuthLifecycleRuntime.ts`, `backend/src/scripts/brunoAuthLifecycle.ts`, helper routes; create `backend/tests/bruno-auth-runtime.test.ts`.

**Interfaces:** `readRunOtp(ref: RunRef, actor: Actor, type: "email-verification" | "forget-password"): Promise<{ otp: string }>` validates the stored run and owned account. `POST /runs/otp` accepts those fields only. Auth setup reserves learner A's email without inserting its user row; registration creates that initially unverified account, whose server-returned ID is recorded after validating the reserved email. Other suites receive verified seeded users.

- [x] Add helper tests rejecting another run's actor/email and unsupported OTP type. Assert returned OTP belongs to the intended account and request type. Run tests red, implement scoped lookup, then rerun green.
- [x] Add ordered `.bru` scenarios with stable IDs `AUTH-register`, `AUTH-verify`, `AUTH-login`, `AUTH-reset`, `AUTH-logout`. Assertions include wrong OTP rejected, correct verification permits login, wrong password denied, reset changes password, consumed OTP denied, old password denied, new password accepted, and exact old credential denied after sign-out.
- [x] Execute `bru run 02-auth --env local --disable-cookies --bail` from `bruno/`. Better Auth source and live runs confirmed verification OTP must be explicitly requested after registration; the scenario now exercises that operation.
- [x] Verify anonymous `/api/v1/auth/session` and direct `/api/auth/session` independently against their explicit contracts. Auth wildcard coverage refers to concrete operations, not every Better Auth plugin route.
- [x] Commit with `test: verify authentication lifecycle and session revocation`.

## Task 5: Cover profile persistence, validation and administrator boundaries

**Files:** Create `bruno/03-profile/folder.bru`, setup/login/cleanup requests and learner/admin profile scenarios; modify `backend/tests/profile-service.test.ts` only for reproduced gaps; add `backend/tests/integration/profile-contract.test.ts` if a persistence fix is needed.

**Interfaces:** Consume Task 2 `RunFixtures` and Task 3 actor selection. Use existing profile and admin-user routes; do not introduce a user-selectable ID on the self-profile API.

- [x] Add `PROFILE-self`, `PROFILE-invalid`, `PROFILE-isolation`, `PROFILE-admin`, `PROFILE-missing` scenarios. Read/write/read assertions compare trimmed name, normalized URL, phone fields and null clearing. Invalid phone/future date leaves the prior profile unchanged.
- [x] Verify updating A leaves B unchanged, learner access to every admin-user route is 403, anonymous access is 401, admin updates only the selected learner, and nonexistent user is 404. Attempted role/email injection must not change those protected fields.
- [x] Run `bru run 03-profile --env local --disable-cookies --bail` independently. Runtime behavior showed unknown self-profile IDs are stripped by Fastify validation; the response still identifies and updates only the session user. Protected admin fields remain unchanged.
- [x] Run `npm run test --workspace=@andv-lms/backend -- --runInBand profile`; rerun the folder and commit with `test: cover profile persistence and access boundaries`.

## Task 6: Fix public visibility and protect learning progress

**Files:** Create `bruno/04-public-courses/` and `bruno/06-learning-access/` with folder/setup/login/cleanup and business requests; modify `backend/src/services/courseService.ts`, `backend/src/db/repository/courseRepository.ts`, `backend/src/routes/api/v1/courses.routes.ts`; create `backend/tests/integration/course-access.test.ts`; inspect `frontend/src/lib/server-api-client.ts`, `frontend/src/features/courses/api/get-course.ts`, `frontend/src/app/[locale]/(public)/courses/[slug]/page.tsx` for DTO compatibility.

**Interfaces:** `findPublicCourseBySlug(slug: string): Promise<PublicCourse | undefined>` and `findLessonAccess(lessonId: string): Promise<{ id: string; courseId: string } | undefined>`. `PublicCourse` retains existing course metadata and curriculum IDs/titles/positions, excluding lesson `description`, `videoKey`, `thumbnailKey` and progress. Existing protected DTOs remain separate.

- [x] Write `public detail hides unpublished courses`, `public curriculum excludes protected content`, `completion requires active enrollment`, `missing lesson is 404`, `repeat completion has one row`, `learners have isolated progress`, and `active enrollment retains archived course access` regressions. Assert 404/403 explicitly and count stored progress rows after rejected/repeated writes.
- [x] Run `npm run test:integration --workspace=@andv-lms/backend -- --runInBand course-access`; confirmed the prior public lookup exposed Draft, curriculum included lesson secrets, and Pending completion returned 200 before fixing.
- [x] Implement published-only public lookup and explicit lesson projection, Active enrollment validation before progress writes, and response-schema errors. Checked frontend consumers; their existing DTO fields remain present.
- [x] Add `PUBLIC-visibility`, `PUBLIC-transition`, `LEARN-access`, `LEARN-progress`, `LEARN-isolation` scenarios. A fixture with both learners actively enrolled proves progress isolation; separate Pending/no-enrollment fixtures prove denial. Read back state after each mutation.
- [x] Rerun integration tests; run `bru run 04-public-courses --env local --disable-cookies --bail` and `bru run 06-learning-access --env local --disable-cookies --bail` independently. Frontend server-client tests and production build pass.
- [x] Commit with `fix: enforce course visibility and learning access`.

## Task 7: Make administration tests prove CRUD, atomic reorder and deletion

**Files:** Create `bruno/05-admin-courses/`; modify course service/repository and `backend/src/routes/api/v1/admin.routes.ts`; create `backend/tests/integration/course-ordering.test.ts`, `backend/tests/integration/course-deletion.test.ts`.

**Interfaces:** `ReorderItem = { id: string; position: number }`; repository `reorderChapters(items: ReorderItem[]): Promise<void>` and `reorderLessons(items: ReorderItem[]): Promise<void>` perform validation and all writes in one transaction. Services retain their existing public success envelope.

- [x] Add regressions: two siblings swap positions; empty/duplicate/mixed-parent/zero/negative/fractional/missing-ID batches reject and preserve all rows; positions colliding with an untouched sibling reject. Include forced write failure after the first update and verify rollback. Invalid batches return 400; unknown referenced IDs return 404.
- [x] Run integration tests red. Validate IDs, positive integer positions, one parent and final sibling-position uniqueness inside a transaction; serialize competing reorder operations for the same parent before validation. Do not use `Promise.all` as a substitute for transaction atomicity.
- [x] Add `ADMIN-crud`, `ADMIN-order`, `ADMIN-cascade`, `ADMIN-stats`, `ADMIN-authorization` requests: create/read/update/read; two chapters/two lessons; exact order read-back; delete with descendants; dashboard deltas for owned changes; recent-course membership using controlled timestamps rather than arbitrary first-row assumptions.
- [x] Verify deleting a chapter removes its lessons/progress and deleting a course removes chapters, lessons/enrollments/progress. Use fresh owned fixtures per destructive scenario; assert surviving sibling resources.
- [x] Run `npm run test:integration --workspace=@andv-lms/backend -- --runInBand course-ordering course-deletion` and `bru run 05-admin-courses --env local`. Verify all admin routes deny learners with valid request payloads.
- [x] Commit with `fix: validate and atomically persist course ordering`.

## Task 8: Verify storage bytes and support recoverable provider cleanup

**Files:** Create `bruno/08-storage/`, `backend/src/scripts/bruno/storageProbe.ts`, `backend/tests/bruno-storage-probe.test.ts`; modify helper routes, run resource ledger and cleanup from Task 2.

**Interfaces:** `inspectOwnedObject(ref: RunRef, key: string): Promise<{ exists: boolean; sha256?: string; contentType?: string; bytes?: number }>` uses provider-authenticated Get/HeadObject. `trackOwnedStorage(ref, key): Promise<void>` verifies key belongs to an upload filename containing the validated run namespace before registration. Helper routes accept only these constrained operations.

- [x] Write tests rejecting foreign keys and presigned URLs, distinguishing absent object from provider permission/network errors, and allowing repeated cleanup. Assert only real provider NotFound maps to `exists: false`.
- [x] Run probe tests red, implement scoped S3 reads/deletion, and rerun green. Save the object key immediately after presign so a failed upload/readback still has a cleanup record.
- [x] Add `STORAGE-upload`, `STORAGE-delete`, `STORAGE-auth`, `STORAGE-validation`: real text/image/video fixtures as representative content types, exact hash/length checks, then API deletion and provider absence check. LMS credentials must not accompany upload URLs.
- [x] Run `bru run 08-storage --env local`; confirm no leftover objects for the run. Preserve authenticated learner uploads; document object ownership enforcement as a separate application-policy gap.
- [x] Commit with `test: verify storage contents and recoverable cleanup`.

## Task 9: Harden enrollment activation and exercise payment failures

**Files:** Create `bruno/07-payment/`, `backend/tests/integration/payment-activation.test.ts`, `backend/tests/integration/checkout-confirmation.test.ts`; modify course service/repository, webhook route, `backend/src/scripts/brunoPaymentRuntime.ts`, `backend/src/scripts/brunoPaymentWebhook.ts`, helper routes and cleanup.

**Interfaces:** Define `ActivationInput = { enrollmentId: string; userId: string; courseId: string; amountMinor: number }`; `activateEnrollment(input: ActivationInput): Promise<"activated" | "already-active">` checks ownership and transitions transactionally without writing userId/courseId. Both confirmation and webhook use this interface. `buildRunPaymentEvent(ref, variant): Promise<{ payload: string; signature: string }>` accepts an enumerated variant (`paid`, `unpaid`, `wrong-owner`, `wrong-course`, `missing-metadata`, `unknown-enrollment`) and derives identifiers server-side from owned fixtures.

- [x] Write regression assertions for paid confirmation success, unpaid confirmation rejection, metadata/customer/current-user mismatch, mismatched enrollment owner/course, missing enrollment, unpaid signed event, sequential and concurrent replay. Expect one Active enrollment, unchanged owner/course, stable amount and one dashboard enrollment increment.
- [x] Use a real integration database and stub only Stripe client responses; exercise HTTP authorization/serialization with `app.inject` where relevant. Confirmed red first: wrong-course confirmation returned 200 before the ownership fix. `npm run test:integration --workspace=@andv-lms/backend -- --runInBand payment-activation checkout-confirmation` passes after the fix.
- [x] Implement ownership-scoped atomic activation, paid-state checks, valid metadata and amount validation. Existing code stores Pending amount as course-price dollars and paid amount as Stripe cents; pin the legacy behavior explicitly (`49` Pending, `4900` Active), never compare them without conversion, and keep replay stable. Do not silently rewrite historical amounts or add a migration to normalize this unrelated legacy representation.
- [x] Ensure checkout confirmation and webhook enforce the same ownership rules; return 403 for authenticated confirmation of another user's payment and 400 for invalid/unpaid confirmation. A valid unpaid completed event is acknowledged without activating. Signed malformed business metadata returns the documented error and leaves DB state unchanged.
- [x] Add `PAYMENT-pending`, `PAYMENT-paid`, `PAYMENT-replay`, `PAYMENT-invalid`, `PAYMENT-enrolled` scenarios: real test checkout initiation, signed synthetic variants, read-back of access and enrolled-list membership for both learners, repeat active enrollment without another checkout. Preserve real signature verification in the HTTP test.
- [x] Track test-created customer/session IDs, expire open test sessions and delete owned test customers during recovery where the provider supports it. Leave provider-retained historical records clearly reported instead of claiming physical deletion. Cleanup returns retained Stripe session IDs separately from retryable resources.
- [x] Rerun integration tests and `bru run 07-payment --env local`; describe this as real checkout initiation plus synthetic signed webhook validation, not actual card payment. Commit with `fix: validate payment enrollment ownership and replay`.

### Task 9 rulings

- Pending enrollment amounts remain dollar-valued while Active amounts remain Stripe minor units; conversion is explicit at activation and historical values are unchanged.
- A valid but unpaid `checkout.session.completed` delivery is acknowledged without granting access. Invalid signed ownership metadata is rejected and leaves enrollment state unchanged.
- Expiring a Checkout Session does not erase its Stripe history. Cleanup records the expired session under `retained`, marks the run cleaned, and separately returns retryable `remaining` resources.

## Task 10: Replace documentation-only coverage with executable inventory checks

**Files:** Create `bruno/coverage/inventory.json`, `bruno/tooling/coverage.ts`, `bruno/tooling/check-coverage.ts`, `bruno/tests/bruno-coverage-inventory.test.ts`; replace `backend/tests/helpers/brunoRouteCoverage.ts` and `backend/tests/bruno-route-coverage.test.ts`; modify `backend/src/app.ts` only to expose registration observation; create generated `docs/testing/bruno-business-coverage.md`.

**Interfaces:** `RouteEntry = { method: string; path: string }`; `CoverageEntry = { route: RouteEntry; access: "public" | "session" | "admin" | "signature" | "helper"; scenarios: { id: string; layer: "bruno" | "backend"; files: string[]; purpose: string }[]; exclusion?: string }`.

`collectRegisteredRoutes(): Promise<RouteEntry[]>` observes `onRoute` before registration, with app/database handles closed afterward. `parseBrunoRequests(root: string): Promise<{ file: string; method: string; url: string }[]>`; `validateCoverage(routes, requests, inventory): string[]`; `renderCoverageReport(inventory, evidence): string` keeps inventory and actual execution status separate. If needed, `build(opts, hooks?: { onRoute?: onRouteHookHandler })` offers the minimal registration seam.

- [x] Add tests for a newly registered route missing inventory, stale request file, wrong HTTP method, normalized parameter/trailing-slash match, public operation covered only by a 401 request, and explicitly excluded generated/helper/OAuth routes. `expect(validateCoverage(...)).toContain(...)` must identify each problem precisely.
- [x] Run tests red. Use the installed Bruno parser from the CLI-compatible version; declare a direct dependency if importing it rather than relying on hoisting. Observe actual Fastify registrations instead of maintaining source-file regex lists.
- [x] Enumerate all product routes and concrete app-used auth operations. Map each to successful/negative/access scenarios at the named layer; add any missing first-party endpoint cases to their business folder. Do not count helper requests as product coverage.
- [x] Provide `npm run test:api:coverage`; it fails on inventory errors and writes the readable report. Report execution as `not-run` unless corresponding run evidence exists. CLI JSON evidence must be redacted before retention.
- [x] Run coverage tests and command; compare with the original route set. Commit with `test: validate Bruno coverage against registered routes`.

### Task 10 rulings

- User-required separation is implemented in commit `ff81218`: no Bruno imports, routes or configuration remain in backend product source. All subsequent tooling stays under `bruno/`.
- Coverage uses CLI-compatible `@usebruno/filestore` 0.10.0 directly and actual Fastify `onRoute` registrations. Parser metadata includes expected response status assertions only to detect public routes with 401-only coverage; this is not execution evidence.
- Fastify HEAD/CORS/Swagger routes are explicitly excluded with reasons. Better Auth wildcard dispatch is expanded into concrete frontend-used operations; external OAuth redirects remain explicitly unverified.
- Inventory contains 73 registrations, 47 product/delegated operations and 160 named scenarios; paid confirmation and atomic/concurrent invariants also reference backend integration tests. Report status defaults to `not-run`.

## Task 11: Unify CLI selection, failure recovery and collection migration

**Files:** Create `bruno/tooling/runner.mjs`, `bruno/tooling/run.mjs`, `bruno/tests/bruno-runner.test.ts`; modify root `package.json`, `bruno/README.md`, `.gitignore`; replace old `scripts/run-bruno-{workflows,payment,edge-lifecycle}.mjs` and superseded numbered Bruno folders after parity; replace old workflow-file/package-script string tests with behavior checks.

**Interfaces:** `runSuites({ suites, baseUrl, env, reportDir }, dependencies): Promise<{ exitCode: number; results: SuiteResult[] }>` launches one Bruno process per selected folder with a fresh RunRef and invokes scoped cleanup in `finally`. `SuiteResult = { suite: string; outcome: "passed" | "failed" | "not-run"; cleanupRemaining: string[] }`. An injectable process/HTTP port allows behavior testing without a live provider.

- [x] Write runner tests: core selects 01–06 and never preflights S3/Stripe; each stateful folder gets one fresh run ID; a failed Bruno process still triggers cleanup; cleanup failure preserves the primary nonzero exit; SIGINT initiates bounded cleanup; helper outage yields recovery instructions; reports redact session cookies, tokens, OTPs and signed URLs.
- [x] Run tests red, implement folder selection without internal request lists, configure only the selected environment, and use the locally installed CLI. Do not put helper secrets or payment signatures in process arguments. Read JSON output through the pinned CLI's actual supported report option.
- [x] Map `test:api`/`test:api:all` to all eight folders, `test:api:core` to 01–06, and add `test:api:auth`, `:profile`, `:public-courses`, `:admin-courses`, `:learning-access`, `:payment`, `:storage`. Smoke selects read-only system/public checks and an anonymous protected check from existing files. Old workflows/edge commands print a migration notice and invoke the relevant new core grouping for one transition period.
- [x] After individual replacement folders pass, remove old duplicate requests/helpers/runners and obsolete filename/source-substring tests. Remove global seed from `test:api`; no obsolete command may still trigger global deletion.
- [x] Add `test:api:cleanup -- --run-id <uuid> --suite <suite>` using owned helper recovery. Document full Desktop prerequisites, per-folder runs, local cookie handling and cleanup after forced interruption.
- [x] Run `npm run test:bruno:tooling -- --runInBand bruno-runner bruno-coverage` and `npm run test:api:core`; commit with `refactor: unify Bruno Desktop and CLI execution`.

### Task 11 rulings

- Removed 140 superseded requests and unscoped seed/runtime helper endpoints after replacement suites passed. All Bruno code and tests remain outside backend.
- Core rerun passed all 160 requests after deleting legacy environment dependencies; profile and learning B logins now use run-owned returned passwords.
- Pinned CLI reports request status independently of assertion results, so report classification checks all test/assertion phases. Reports whitelist non-secret fields and primary exit codes survive cleanup or report-write failures.
- Independent review found recovery gaps around signup/checkout tracking and setup persistence/retry. Regression tests now cover reserved-email recovery, preparing manifests, tracked-resource preservation and provider discovery before database deletion. Added 25 missing anonymous scenarios; coverage enforces LMS 401 and admin learner 403 separately.
- Native Desktop execution remains a separate manual verification gate; CLI success does not prove Desktop parity.

## Task 12: Verify the full contract and publish evidence

**Files:** Update `docs/testing/bruno-verification.md`, generated `docs/testing/bruno-business-coverage.md`, `bruno/README.md` and root `README.md` commands. No report/presentation redesign is included.

**Interfaces:** Consume the runner's per-suite results and inventory validator. Redacted reports contain command, versions, date, result, cleanup status and specific unverified scenarios.

- [x] Run `npm run test`, `npm run build`, `npm run check`, `npm run test:integration`, and `npm run test:api:coverage`. Record exact results and distinguish pre-existing failures involving user-deleted documentation.
- [x] Run each named suite command independently, then `npm run test:api` twice. Verify authentication isolation, persisted business results and no owned DB/S3 leftovers. Record unavoidable retained Stripe test history separately.
- [x] Induce an assertion failure on a throwaway copy, then a cleanup failure; verify original failure survives and recovery deletes only that run. Interrupt a run, restart the helper and invoke cleanup by RunRef. Verify a second run and an unrelated `bruno-*` course survive.
- [x] Validate full one-click Desktop and independent folders using the same collection. Record the Desktop version; if unavailable, explicitly mark manual verification outstanding and provide the exact steps instead of inferring parity from CLI.
- [x] Self-review coverage against every spec table row and ask for whole-branch code review using requesting-code-review. Address findings with focused regressions, then rerun only affected checks plus required final gates.
- [x] Commit evidence/docs with `docs: record Bruno business coverage verification`; use finishing-a-development-branch for integration handoff. Do not claim complete while required checks are blocked or known in-scope regressions remain.

### Task 12 rulings

- Final automated evidence: backend34, tooling65, integration31 pass; frontend138/139 with only the preserved deleted-document baseline failure. Build/check pass. Full collection220/220 twice; all ten isolated DB tables empty and six final owned S3 keys confirmed absent. One expired Stripe session per payment run remains provider history, not a cleanup failure.
- Whole-change independent review and follow-ups were completed. Initial ownership/setup/authorization gaps were reproduced and fixed; later auth/payment/S3 completion is now recoverable through repeated reconciliation. No remaining Critical/Important review findings.
- Native Desktop could not be operated: manual verification and version are explicitly outstanding with exact steps. CLI success is not Desktop evidence.
- User selected the current branch, so commits remain locally on main; no worktree/merge/push/PR is required. Full repository green cannot be claimed while the user's pre-existing frontend documentation deletion remains.

## Plan self-review

- Spec architecture and independent runs: Tasks 2–3 and 11.
- All eight business areas: Tasks 3–9; endpoint inventory closure: Task 10.
- Cookie isolation, interrupted cleanup, reorder rollback and payment ownership: explicit tests in Tasks 2–3, 7, 9 and 11.
- Provider boundaries, helper gating, public DTO compatibility and archived access: Tasks 2, 6, 8–9.
- Low-value test replacement, repeat runs, truthful coverage and Desktop evidence: Tasks 10–12.
- Execution and the current branch were approved by the user; the recorded results and remaining manual gate are in docs/testing/bruno-verification.md.
