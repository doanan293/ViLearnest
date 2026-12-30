# Monorepo and Clean Architecture Refactor Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Turn ViLearnest into an npm workspaces monorepo with a Clean Architecture Fastify API, a feature-based Next.js web app, shared typed API packages ready for React Native, and rules that a command enforces.

**Architecture:** Tooling moves first while the old tests protect behavior, then folders move, then checks are added. New API layers are built beside the old code and take over in one cutover (Task 15), followed at once by the web (Task 16). Caching comes last. Production changes are separate stages run by the owner.

**Tech Stack:** Node 24, npm workspaces, Turborepo, TypeScript 7.1+, Fastify 5, Zod 4, Drizzle, PostgreSQL 17, Better Auth 1.7, Stripe, Next.js 16.5, React 19.3, TanStack Query, Jest 30 with `@swc/jest`, Playwright, Bruno, Biome, dependency-cruiser, Knip, Lefthook, gitleaks.

**Spec:** `docs/superpowers/specs/2026-12-30-monorepo-clean-architecture-design.md`. Read it together with this plan. It holds the layer table, endpoint table, use-case list and rule table that tasks refer to.

## Global Constraints

- `backend/.env` points at the live Neon database. Never run the API, scripts, migrations or tests with it. Use `TEST_DATABASE_URL=postgres://postgres:local@localhost:5440/vilearnest_test` and set `DATABASE_URL` to the same value for servers.
- Never print, commit or copy values from `.env` files into output.
- Never touch production: no deploy, migration, `vercel --prod` or live provider call. Those are owner steps in Tasks 21 and 22.
- Work on branch `refactor/monorepo`. Commit after each task with a Conventional Commit subject. Do not push or open a pull request until the owner says so.
- `docs/superpowers` is tracked since `471909e`. Commit changes to the spec and this plan with the task they belong to.
- Paths `/api/v1/webhooks/stripe` and `/api/auth/*`, cookie names, password hashing, and database table and column names do not change. Existing migrations are never edited.
- No `biome-ignore`, `@ts-ignore`, `@ts-nocheck` or `as any`. `@ts-expect-error` only in tests. No rule is relaxed to make code pass.
- Locales are exactly `en` and `vi`; an unknown locale means `en`.
- `Course.price` is whole dollars. All other money in the domain is integer cents, named `amountMinor`.
- Upload limits: images 5 MB (`5 * 1024 * 1024`), course videos 5000 MB (`5000 * 1024 * 1024`).
- Dependency versions are exact. `@types/node` stays on major 24.
- Until Task 7, commands use the old folders. From Task 7 on, "API" is `services/api` and "web" is `apps/web`.

"All suites" below means, in separate terminals or parallel jobs where they do not share a database: static checks, typechecks, unit tests, API integration, Bruno integration, E2E, Bruno `core`. The integration, E2E and Bruno suites share one test database, so run those one after another.

## Review Focus

1. A file name with spaces, Vietnamese letters, slashes or `..` must give a safe storage key and still upload. Test owner: Task 13.
2. A proxy or outage returning an HTML error page instead of problem+json must become a normal error message, not a JSON parse crash. Test owner: Task 14.
3. A course price changed between starting and paying a checkout: the mismatch must be refused, leave the enrollment pending, and be logged with the enrollment id so the owner can refund or fix it. Test owner: Task 11.
4. A session that expires while a form is open: saving must show the translated "sign in again" message and keep what was typed. Test owner: Task 16.
5. The API being down while a cached public page refreshes: visitors keep the last good page or see the error page, never an empty list or made-up course. Test owner: Task 19.

---

### Task 1: Branch and baseline

**Files:**
- Create: `docs/testing/refactor-baseline.md`

**Interfaces:**
- Produces: the test counts that Tasks 4 to 7 compare against.

- [ ] **Step 1:** `git switch -c refactor/monorepo`, then `npm ci`. Expected: `npx biome --version` prints 2.4.16.
- [ ] **Step 2:** Start the database if port 5440 is free:

```bash
docker run -d --name vilearnest-test-db -e POSTGRES_PASSWORD=local -e POSTGRES_DB=vilearnest_test -p 5440:5432 postgres:17
export TEST_DATABASE_URL=postgres://postgres:local@localhost:5440/vilearnest_test
DATABASE_URL=$TEST_DATABASE_URL npm run db:migrate
```

If Docker is not running, stop and ask the owner to start it. If `drizzle-kit` loads `backend/.env`, confirm the explicit variable wins before running it: print only the host name.

- [ ] **Step 3:** Run all suites. Record suite name, file count, test count and result in `docs/testing/refactor-baseline.md`. Record failures as they are; do not fix them here.
- [ ] **Step 4:** Commit the skills that are already in the tree and the baseline, as two commits: `chore: add agent skills` (`.agents`, `.claude`, `skills-lock.json`) and `docs: record refactor baseline`.

### Task 2: Safety tests for behavior the refactor changes

**Files:**
- Create: `backend/tests/unit/storage-routes.test.ts`, `backend/tests/integration/admin-access.test.ts`
- Modify: `backend/tests/unit/webhook-route.test.ts`

- [ ] **Step 1:** `admin-access.test.ts`: for every route under `/api/v1/admin` (collect them with the `onRoute` hook that `build()` accepts), an anonymous request gets 401 and a learner's request gets 403. Expected: PASS on the old code.
- [ ] **Step 2:** `storage-routes.test.ts`: anonymous `POST /storage/presigned` and `DELETE /storage/files` get 401. Expected: PASS.
- [ ] **Step 3:** `webhook-route.test.ts`: add cases for a missing body (400), a bad signature (400), and an unhandled event type (200 with `{ received: true }`). Expected: PASS.
- [ ] **Step 4:** Commit `test: cover admin, storage and webhook access`.

### Task 3: Declare dependencies where they are used

**Files:**
- Create: `.nvmrc` (`24`)
- Modify: `package.json`, `backend/package.json`, `frontend/package.json`, `bruno/package.json`, `package-lock.json`, `frontend/tests/e2e/run-server.mjs`

**Interfaces:**
- Produces: workspace `@vilearnest/bruno`; root scripts keep their current names.

- [ ] **Step 1:** Add `bruno` to `workspaces`, name it `@vilearnest/bruno`, and set root `"engines": { "node": "24.x" }` and `"packageManager"` to the npm version in use.
- [ ] **Step 2:** Run `npx knip --include unlisted` and declare each reported package in the workspace that imports it. Bruno needs at least `@aws-sdk/client-s3`, `@fastify/cors`, `@jest/globals`, `@usebruno/cli`, `@usebruno/filestore`, `better-auth`, `drizzle-orm`, `fastify`, `stripe`. Keep versions equal to the locked ones.
- [ ] **Step 3:** Resolve `next` in `run-server.mjs` with `createRequire(import.meta.url).resolve("next/dist/bin/next")` instead of a root `node_modules` path.
- [ ] **Step 4:** `npm ci`, then all suites. Expected: baseline counts and results.
- [ ] **Step 5:** Commit `build: declare dependencies in the workspace that uses them`.

### Task 4: Replace `ts-jest` with `@swc/jest`

**Files:**
- Modify: `backend/jest.config.mjs`, `backend/jest.integration.config.mjs`, `frontend/jest.config.mjs`, `bruno/jest.config.mjs`, `bruno/jest.integration.config.mjs`, the workspaces' `package.json`

- [ ] **Step 1:** API and Bruno: `transform` uses `@swc/jest` with TypeScript syntax, target `es2024`, module `es6`; keep `extensionsToTreatAsEsm`, the `.js` module name mapping and `--experimental-vm-modules`. Web: module `commonjs`, `jsx: automatic`, `tsx: true`; keep `jsdom` and the `@/` mapping.
- [ ] **Step 2:** Remove `ts-jest`. Add `typecheck` and `typecheck:tests` scripts to every workspace, because SWC does not check types. Fix type errors that appear in test files.
- [ ] **Step 3:** Run unit and integration suites and typechecks. Expected: the same file and test counts as the baseline plus Task 2.
- [ ] **Step 4:** Commit `test: run jest through swc`.

### Task 5: Upgrade dependencies

**Files:**
- Modify: root and workspace `package.json` files, `package-lock.json`, and code each migration guide requires

- [ ] **Step 1:** Remove dependencies nothing imports (check with `npx knip --dependencies` and a text search for config-only use).
- [ ] **Step 2:** Apply all minor and patch updates, including Next.js 16.5, React 19.3, Fastify 5.12, Biome 2.6 and Jest 30.5. Pin exact versions. All suites pass. Commit `build: update minor and patch dependencies`.
- [ ] **Step 3:** Better Auth 1.7 alone. Read its upgrade notes. Before upgrading, create a user, a session and a password account in the test database with the old version; add `backend/tests/integration/auth-compatibility.test.ts` that loads those rows as a fixture and asserts the old session cookie is accepted and the old password signs in. If the release needs a schema change, stop and report it to the owner. Commit.
- [ ] **Step 4:** One commit per group, reading each migration guide first and running all suites after it: `postgres` 4; `stripe` 23 with its pinned `apiVersion`; Fastify plugins (`@fastify/cors` 11, `@fastify/swagger-ui` 6, `fastify-raw-body` 6); `@usebruno/*`; `react-dropzone` 20; `@tanstack/react-table` 9; `recharts` 3; `@hookform/resolvers` 7; `lucide-react` 1; the rest (`uuid`, `html-react-parser`, `@vercel/speed-insights`, `@testing-library/jest-dom`).
- [ ] **Step 5:** After `recharts`, `react-dropzone` and `react-table`, open the admin dashboard, upload field and user list in a browser against the test database and compare with `main`. Expected: no visual or console errors.
- [ ] **Step 6:** If two latest versions conflict, use the newest working one and note the reason in `docs/engineering-guide.md` (created in Task 8; keep a list until then).

### Task 6: TypeScript 7

**Files:**
- Modify: workspace `package.json` files, `backend/tsconfig.json`, `frontend/tsconfig.json`, `backend/scripts/check-boundaries.mjs`

- [ ] **Step 1:** Upgrade `typescript` to the latest 7.1+ release. `check-boundaries.mjs` uses the old compiler API: port its parsing to `oxc-parser` and resolution to `oxc-resolver`, keeping `backend/tests/unit/architecture-boundaries.test.ts` green. Task 8 removes this script.
- [ ] **Step 2:** Run all typechecks, unit tests and `next build`. Expected: PASS.
- [ ] **Step 3:** Prove the Vercel build. Ask the owner to run `vercel pull` for a preview environment, then run `vercel build` in the API folder. If it fails with TS2688, set `typeRoots` to `["./node_modules/@types"]`. If it still fails, bundle `src/index.ts` with esbuild as the build command. Record the working setup in `README.md`. Do not start Task 7 until this passes, or the owner agrees to check it later with a preview deployment.
- [ ] **Step 4:** Commit `build: upgrade to TypeScript 7`.

### Task 7: Move folders

**Files:**
- Move: `backend` to `services/api`, `frontend` to `apps/web`, `services/api/src/scripts` to `services/api/scripts`
- Create: `turbo.json`
- Modify: root `package.json` (workspaces `apps/*`, `services/*`, `packages/*`, `bruno`), `.gitignore`, `.vercelignore`, `README.md`, `AGENTS.md`, `bruno/**` imports, `apps/web/tests/e2e/*`, tests that read files by path, `docs/testing/*.md`

- [ ] **Step 1:** `git mv` the folders. Move the local ignored `.env` files with them without printing them. Rename packages to `@vilearnest/api` and `@vilearnest/web`.
- [ ] **Step 2:** Fix paths only. Find them with `git grep -nE "backend|frontend"`. No logic changes in this commit.
- [ ] **Step 3:** `turbo.json` tasks: `build` (depends on `^build`), `typecheck`, `test` (both depend on `^build`), `dev` (persistent, no cache). Root scripts call Turborepo.
- [ ] **Step 4:** All suites. Expected: unchanged counts. `git log --follow services/api/src/index.ts` shows history from before the move.
- [ ] **Step 5:** Commit `refactor: move apps and services into the monorepo layout`.

### Task 8: Rules, hooks and CI

**Files:**
- Create: `biome.json`, `.dependency-cruiser.cjs`, `knip.json`, `lefthook.yml`, `commitlint.config.mjs`, `.gitleaks.toml`, `packages/tsconfig/{package.json,base.json,node.json,next.json,library.json}`, `packages/repo-checks/{package.json,src/source-rules.mjs,src/version-rules.mjs,src/guide-rules.mjs,tests/*.test.mjs,tests/fixtures/**}`, `docs/engineering-guide.md`, `CLAUDE.md`, `services/api/{AGENTS,CLAUDE}.md`, `apps/web/{AGENTS,CLAUDE}.md`, `packages/{AGENTS,CLAUDE}.md`, `.github/{workflows/ci.yml,pull_request_template.md,CONTRIBUTING.md,dependabot.yml}`
- Delete: workspace `biome.json` files, `services/api/scripts/check-boundaries.mjs`, `services/api/tests/unit/architecture-boundaries.test.ts`

**Interfaces:**
- Produces: `npm run verify`; `checkSource(files: string[], options: { requireJsdoc: string[] }): Violation[]` where `Violation = { file: string; line: number; rule: "jsdoc" | "escape-hatch"; message: string }`; `REFACTORED_PATHS` in `packages/repo-checks/src/refactored-paths.mjs`, the list of globs where new strict rules already apply.

- [ ] **Step 1:** Write failing tests in `packages/repo-checks/tests`. One small fixture tree per rule must be reported by dependency-cruiser: `domain` importing `infra`; `application` importing Fastify; `application/a` importing `application/b`; `infra/a` importing `infra/b`; `api/routes` importing `infra`; `domain` importing `@vilearnest/contracts`; a cycle; web importing the API; web `lib` importing a feature; importing `@/features/x/lib/y` from outside feature `x`; `src` importing `tests`; an undeclared package; a type-only import that breaks a layer. Also: `// biome-ignore`, `@ts-ignore`, `@ts-nocheck`, `as any`, `@ts-expect-error` outside tests, and an exported use case without JSDoc are reported by `checkSource`. Two workspaces asking for different versions of one package are reported by `checkVersions(root: string): string[]`. A clean fixture reports nothing.
- [ ] **Step 2:** Run them. Expected: FAIL.
- [ ] **Step 3:** Write the dependency-cruiser config (`tsPreCompilationDeps: true`, all severities `error`) from the spec's layer table and web import direction, `checkSource` with `oxc-parser`, and `checkVersions`. Expected: PASS.
- [ ] **Step 4:** Root `biome.json` with the spec's settings, every rule `error`. Exclude `.agents`, `.claude/skills`, generated files and `drizzle`. `noExcessiveLinesPerFunction`: 40, web 80, off for `apps/web/src/components/ui` and tests. Reformat everything in its own commit `style: apply shared biome config`, and add that commit to `.git-blame-ignore-revs`.
- [ ] **Step 5:** `packages/tsconfig` presets with every flag in the spec's Types row. Old code that fails a strict flag or new lint rule is excluded by leaving it out of `REFACTORED_PATHS`, which Biome overrides, the strict tsconfig projects and dependency-cruiser read. Later tasks add paths; Task 18 deletes the list.
- [ ] **Step 6:** `docs/engineering-guide.md`: rules from the spec's API, web, contract, tests, rules and dependency sections, each ending with `[check]` or `[review]`. `guide-rules.mjs` fails on a rule without a known check, and when root `AGENTS.md` plus the guide exceed 250 lines. Test both failures. Nested `AGENTS.md` files hold short local rules. Each `CLAUDE.md` contains only `@AGENTS.md`.
- [ ] **Step 7:** `lefthook.yml`: pre-commit runs Biome on staged files, `gitleaks git --pre-commit --staged`, dependency-cruiser; commit-msg runs commitlint; pre-push runs typecheck and unit tests. `prepare` installs it. Check that a commit with subject `bad message` is refused and that a staged fake private key is refused.
- [ ] **Step 8:** `npm run verify` runs Biome, dependency-cruiser, Knip, `checkSource`, `checkVersions`, guide rules, typecheck and unit tests, in parallel through Turborepo.
- [ ] **Step 9:** `ci.yml` jobs on pull requests and `main`, Node 24, `npm ci`: `verify`; `integration` with a `postgres:17` service; `e2e` with the same service and Chromium; `secret-scan`. Only dummy provider values. It first runs when the owner allows a push.
- [ ] **Step 10:** `npm run verify` passes. Commit `build: enforce repository rules with checks, hooks and CI`.

### Task 9: `@vilearnest/contracts`

**Files:**
- Create: `packages/contracts/{package.json,tsconfig.json,jest.config.mjs}`, `packages/contracts/src/{index,common,problem,courses,course-admin,enrollments,learning,profiles,storage,dashboard,accounts}.ts`, `packages/contracts/tests/*.test.ts`

**Interfaces:**
- Produces, as Zod schemas with an inferred type of the same name without `Schema`:
  - common: `localeSchema`, `courseLevelSchema`, `courseStatusSchema`, `courseCategorySchema`, `localeQuerySchema` (unknown value becomes `en`), `LIMITS`
  - problem: `problemSchema` `{ type, title, status, detail, code }`, `PROBLEM_CODES` (const array), `ProblemCode`
  - courses: `courseSummarySchema` (no long description), `courseDetailSchema` (`chapters[].lessons[]`)
  - course-admin: `adminCourseSchema`, `adminCourseDetailSchema`, `adminLessonSchema`, `courseInputSchema`, `chapterInputSchema`, `lessonInputSchema`, `orderInputSchema` `{ items: { id, position }[] }`
  - enrollments: `startEnrollmentInputSchema` `{ courseId, locale }`, `startEnrollmentResultSchema` (union on `status`: `active`, or `pending` with `checkoutUrl`), `confirmEnrollmentInputSchema` `{ sessionId }`, `enrollmentStateSchema` `{ enrolled }`, `enrolledCourseSchema`
  - learning: `courseOutlineSchema` (each lesson has `completed: boolean`), `lessonContentSchema`
  - profiles: `profileSchema`, `profileInputSchema`, `userSummarySchema`
  - storage: `uploadInputSchema` `{ purpose: "avatar" | "course-media", filename, contentType, size, userId? }`, `uploadResultSchema` `{ uploadUrl, key }`, `deleteFileInputSchema` `{ key }`
  - dashboard: `dashboardStatsSchema`, `enrollmentStatsSchema`; accounts: `emailExistsInputSchema`, `emailExistsResultSchema`, `sessionSchema`

- [ ] **Step 1:** Write failing tests. Input rules keep today's limits from `apps/web/src/lib/zodSchemas.ts` and the API's JSON schemas; where the two differ, the stricter API rule wins. Assert: a course without a title in either language fails on path `titleEn`; unknown body keys fail; `localeQuerySchema.parse({ locale: "fr" }).locale === "en"`; order input rejects position 0, duplicate ids and an empty list; upload size must be a positive integer; a missing optional lesson field stays absent rather than becoming null.
- [ ] **Step 2:** Implement. Dates are ISO strings on the wire. Descriptions stay TipTap JSON strings. Compile to `dist`; `exports` has `types` and `default`.
- [ ] **Step 3:** Tests and `npm run verify` pass. Add `packages/contracts/**` to `REFACTORED_PATHS`. Commit `feat: add shared API contracts`.

### Task 10: API foundation

**Files:**
- Create in `services/api/src`: `shared/{errors,settings,locale}.ts`, `domain/users/{actor,ports}.ts`, `domain/courses/localized-text.ts`, `api/{errors,auth,app,container}.ts`, `infra/better-auth/auth.ts`, `infra/email/resend-email-sender.ts`, `infra/arcjet/request-shield.ts`, `infra/drizzle/{client,schema}.ts`
- Test: mirrored files under `services/api/tests`, `services/api/tests/fakes/index.ts`

**Interfaces:**
- Produces:
  - `class AppError extends Error { readonly code: string }` and subclasses `InvalidInputError`, `UnauthenticatedError`, `ForbiddenError`, `NotFoundError`, `ConflictError`, `RateLimitedError`, `ServiceUnavailableError`, each `(code: string, detail: string)`
  - `type Actor = { userId: string; role: "admin" | "user" }`; `assertAdmin(actor: Actor): void` throws `ForbiddenError("ADMIN_REQUIRED", …)`
  - `loadSettings(env: NodeJS.ProcessEnv): Settings`
  - `createDatabase(url: string): { db: Database; close(): Promise<void> }`
  - `createAuth(deps: { db: Database; settings: Settings; email: EmailSender }): Auth`
  - `type SessionReader = { read(headers: Headers): Promise<{ actor: Actor; session: Session } | null> }`; `requireActor(request): Promise<Actor>` throws `UnauthenticatedError("SESSION_REQUIRED", …)`
  - `createContainer(settings: Settings, overrides?: Partial<Adapters>): Container`, where `Container` is `{ useCases, sessionReader, shield, auth, close }`
  - `buildApp(container: Container, options?: FastifyServerOptions): Promise<FastifyInstance>`
  - `pickText`, `localizeCourse`, `localizeChapter`, `localizeLesson` keep the behavior of `src/lib/localize.ts`

- [ ] **Step 1:** Failing tests:
  - `settings`: production without `STRIPE_SECRET_KEY` throws an error naming that variable and no values; every name in the spec's required list is covered by a table test; `development` and `test` accept the old mock defaults; `NEXT_PUBLIC_S3_BUCKET_NAME_IMAGES`, then `AWS_BUCKET_NAME`, still set the bucket; trusted origins are a list containing `FRONTEND_URL`.
  - `errors`: each subclass maps to 400, 401, 403, 404, 409, 429, 503 with `application/problem+json` and its `code`; Zod validation gives 400 `VALIDATION_ERROR` naming the field; an unknown route gives 404 `ROUTE_NOT_FOUND`; an unexpected error gives 500 `INTERNAL_ERROR` without its message.
  - `localized-text`: port `tests/unit/localize.test.ts`.
- [ ] **Step 2:** Implement. Use `fastify-type-provider-zod` for validation, serialization and OpenAPI. The old app keeps serving; `buildApp` is only used by new tests. `infra/drizzle/schema.ts` is the moved schema with TypeScript names `courses`, `chapters`, `lessons`, `enrollments`, `lessonProgress` and relation names `chapters`, `lessons`, `progress`; database names stay. The old `db/schema.ts` re-exports what old code needs until Task 15.
- [ ] **Step 3:** `drizzle-kit generate` reports no schema change. `npm run verify` and integration pass. Add the new folders to `REFACTORED_PATHS`. Commit `feat(api): add clean architecture foundation`.

### Task 11: Enrollments, payments and money

**Files:**
- Create in `services/api/src`: `domain/enrollments/{enrollment,money,ports,errors}.ts`, `application/enrollments/{start-enrollment,confirm-checkout,handle-payment-event,check-enrollment,list-enrolled-courses}.ts`, `infra/drizzle/enrollment-repository.ts`, `infra/stripe/stripe-payment-gateway.ts`
- Create: next `services/api/drizzle/*.sql` migration from `drizzle-kit generate`
- Test: `tests/domain/enrollments/*.test.ts`, `tests/application/enrollments/*.test.ts`, `tests/infra/stripe/*.test.ts`, `tests/integration/{enrollment-repository,enrollment-amount-migration}.test.ts`

**Interfaces:**
- Consumes: Task 10 errors and `Actor`.
- Produces:
  - `dollarsToCents(dollars: number): number`; `storedAmountToCents(row: { amount: number; status: EnrollmentStatus }): number`
  - `type Enrollment = { id; userId; courseId; status: "Pending" | "Active" | "Cancelled"; amountMinor: number }`
  - `EnrollmentRepository { find(userId, courseId): Promise<Enrollment | null>; startPending(input: { userId; courseId; amountMinor }): Promise<Enrollment>; activate(input: { enrollmentId; userId; courseId; amountMinor }): Promise<"activated" | "already-active">; listActiveCourses(userId): Promise<EnrolledCourse[]> }`
  - `PaymentGateway { createCustomer(input: { userId; email; name }): Promise<string>; createCheckout(input: CheckoutRequest): Promise<{ url: string }>; getCheckout(id: string): Promise<Checkout>; parseEvent(rawBody: Buffer, signature: string): PaymentEvent }`
  - `type Checkout = { paid: boolean; customerId: string | null; userId: string | null; courseId: string | null; enrollmentId: string | null; amountMinor: number | null }`; `type PaymentEvent = { type: "checkout-completed"; checkout: Checkout } | { type: "ignored" }`

- [ ] **Step 1:** Failing domain tests: `dollarsToCents(99) === 9900`; it rejects negative, fractional and unsafe numbers; `storedAmountToCents` gives 9900 for `{ 99, Pending }`, 9900 for `{ 9900, Active }`, 9900 for `{ 99, Cancelled }`.
- [ ] **Step 2:** Failing use-case tests with fakes. Port every payment case in `tests/unit/course-service.test.ts`. Add: an unknown course is 404 `COURSE_NOT_FOUND` (was a 200 with an error body); a draft or archived course cannot be enrolled in, 404; an active enrollment returns `{ status: "active" }` without calling the gateway; another user's session is refused; a changed price gives 400 `PAYMENT_AMOUNT_MISMATCH`, leaves the enrollment pending and logs the enrollment id; provider failures become 503 `PAYMENT_UNAVAILABLE`.
- [ ] **Step 3:** Implement the domain, use cases and Stripe adapter. Stripe types stay in `infra/stripe`.
- [ ] **Step 4:** Migration: add nullable integer `amountMinor` to `Enrollment` and the indexes on `Chapter(courseId)`, `Lesson(chapterId)`, `Enrollment(courseId)`. No backfill; release 2 computes all rows. Test that existing rows survive unchanged.
- [ ] **Step 5:** Failing repository integration tests, then implement: writes fill both columns, with `amount` in its old meaning; reads use `storedAmountToCents` and ignore `amountMinor`, proven by a row whose `amountMinor` is stale; two concurrent activations give one `activated` and one `already-active`; port `payment-activation.test.ts` and `checkout-confirmation.test.ts` cases.
- [ ] **Step 6:** `npm run verify` and integration pass. Commit `feat(api): add enrollment use cases with amounts in cents`.

### Task 12: Courses and learning

**Files:**
- Create in `services/api/src`: `domain/courses/{course,ordering,ports,errors}.ts`, `domain/learning/{ports,access}.ts`, one file per use case in `application/courses` and `application/learning` named in kebab-case after the spec's list, `infra/drizzle/{course-repository,lesson-progress-repository}.ts`
- Test: mirrored unit tests, `tests/integration/course-repository.test.ts`

**Interfaces:**
- Consumes: `EnrollmentRepository.find`, `assertAdmin`, localization functions.
- Produces: `CourseRepository` split by need into `CourseReader`, `CourseWriter`, `LessonReader`; `LessonProgressRepository { complete(userId, lessonId): Promise<void> }`; `validateOrder(items: OrderItem[], siblings: OrderItem[]): void`; `CourseWriter.reorderChapters(courseId: string, items)` and `reorderLessons(chapterId: string, items)`; use cases with `execute(actor: Actor, …)`, or `execute(…)` for public reads.

- [ ] **Step 1:** Failing unit tests. Port the course and learning cases of `course-service.test.ts` and the ordering rules. Add: every admin use case refuses a `user` actor before touching a port (one table test over all of them); a lesson from another course or without an active enrollment is 403 `NOT_ENROLLED`; updating one language keeps the other; creating a course with a used slug is 409 `COURSE_SLUG_TAKEN`; updating or deleting a missing item is 404; public results contain only `Published` courses and no `videoKey`, `stripePriceId` or `userId`.
- [ ] **Step 2:** Implement domain and use cases.
- [ ] **Step 3:** Repository integration tests, then implement: port `course-ordering`, `course-access` and `course-deletion`. Add: ordering items that belong to a different course than the path is refused and changes nothing; the published list query does not select descriptions.
- [ ] **Step 4:** `npm run verify` and integration pass. Commit `feat(api): add course and learning use cases`.

### Task 13: Profiles, storage, dashboard and accounts

**Files:**
- Create in `services/api/src`: `domain/users/profile.ts`, `domain/storage/{upload-policy,ports,errors}.ts`, use cases in `application/{profiles,storage,dashboard,accounts}`, `infra/drizzle/{profile,user}-repository.ts`, `infra/drizzle/dashboard-reader.ts`, `infra/s3/s3-file-storage.ts`
- Test: mirrored unit tests, `tests/integration/profile-repository.test.ts`

**Interfaces:**
- Produces:
  - `planUpload(actor: Actor, input: UploadInput, now: Date): { key: string; contentType: string; size: number }`
  - `FileStorage { signUpload(input: { key; contentType; size }): Promise<string>; delete(key: string): Promise<void> }`
  - `StorageUsage { isUsedByCourseOrLesson(key: string): Promise<boolean> }`
  - `assertAvatarAllowed(input: { next: string | null; current: string | null; targetUserId: string }): void`

- [ ] **Step 1:** Failing upload tests:
  - learner, `avatar`, `image/png`, 5 MB: key starts with `avatars/<userId>/`; one byte more is 400 `FILE_TOO_LARGE`; `video/mp4` or `image/svg+xml` is 400 `FILE_TYPE_NOT_ALLOWED`
  - learner asking for `course-media`, or for another `userId`: 403; admin with `userId`: key is under that user
  - admin `course-media`: image up to 5 MB, video up to 5000 MB, key under `courses/`
  - file name `../Ảnh bìa / 1.png` gives a key with exactly the expected folder depth, only `[a-z0-9._-]` in the last part, and the `.png` ending; two uploads of one name give different keys
- [ ] **Step 2:** Failing delete tests: a learner deletes own `avatars/<id>/x`; is refused for `avatars/<other>/x`, `avatars/<id>-evil/x`, `courses/x` and any other `uploads/` key; may delete a legacy `uploads/` key that is their current image and unused by courses; is refused when a course or lesson uses it; an admin may delete any key.
- [ ] **Step 3:** Failing profile tests: port `profile-service.test.ts`. An image may be null, the unchanged current value, or under the target user's `avatars/`; a course file key is 400 `AVATAR_NOT_ALLOWED`; an existing Google or GitHub image URL can be kept.
- [ ] **Step 4:** Implement. The S3 test signs with fake credentials and asserts `X-Amz-SignedHeaders` includes `content-length` and `content-type`. `CheckEmailExists` trims and lowercases. Enrollment stats return 30 UTC days including days with zero.
- [ ] **Step 5:** `npm run verify` and integration pass. Commit `feat(api): add profile, storage and dashboard use cases`.

### Task 14: `@vilearnest/api-client`

**Files:**
- Create: `packages/api-client/{package.json,tsconfig.json,jest.config.mjs}`, `packages/api-client/src/{index,request,errors}.ts`, `packages/api-client/src/resources/{courses,enrollments,learning,course-admin,profiles,storage,dashboard,accounts}.ts`, `packages/api-client/tests/*.test.ts`

**Interfaces:**
- Consumes: Task 9 types.
- Produces: `createApiClient(options: { baseUrl: string; fetch?: typeof fetch; getHeaders?: () => HeadersInit | Promise<HeadersInit>; credentials?: RequestCredentials }): ApiClient` with `courses`, `enrollments`, `learning`, `courseAdmin`, `profiles`, `storage`, `dashboard`, `accounts`; `class ApiError extends Error { status: number; code: ProblemCode | "NETWORK_ERROR" | "UNKNOWN_ERROR"; detail: string }`. Every method accepts an optional `{ signal }` last argument.

- [ ] **Step 1:** Failing tests with a fake `fetch`: one table test asserts method, path, query and body for every endpoint in the spec; path values are URL-encoded; 204 resolves to `undefined`; a problem body becomes `ApiError` with its code; an HTML 502 page becomes `UNKNOWN_ERROR` with status 502; a rejected fetch becomes `NETWORK_ERROR`; an abort stays an abort; `credentials` and `getHeaders` are passed through.
- [ ] **Step 2:** Implement. The tsconfig has no `dom` or `node` library beyond the fetch types it declares, so browser-only code fails to compile. dependency-cruiser allows only contracts as an import.
- [ ] **Step 3:** `npm run verify` passes. Commit `feat: add typed API client`.

### Task 15: API cutover, Bruno and removal of old API code

**Files:**
- Create: `services/api/src/api/routes/{courses,enrollments,lessons,profile,storage,admin-courses,admin-lessons,admin-users,admin-dashboard,accounts,health,stripe-webhook,better-auth}.ts`, `services/api/tests/api/*.test.ts`
- Modify: `services/api/src/index.ts`, `services/api/scripts/*.ts`, `services/api/tests/support/*`, `bruno/**/*.bru`, `bruno/tooling/**`, `bruno/coverage/inventory.json`, `docs/testing/bruno-business-coverage.md`
- Delete: `services/api/src/{auth.ts,build-app.ts,config,controllers,db,lib,plugins,routes,services,utils}` and tests that only covered them

**Interfaces:**
- Consumes: `buildApp`, `createContainer`, all use cases, contracts.
- Produces: the HTTP API in the spec's "HTTP contract" section.

- [ ] **Step 1:** Failing route tests with `app.inject` and fakes: every route has request, response and error schemas (collected with `onRoute`, failing by name); each endpoint in the spec's table answers with the listed status and shape; old paths give 404; `GET /api/v1/auth/session` is 401 without a session; `accounts/email-exists` and `/api/auth/*` give 429 when the shield denies; the webhook gives 400 for a bad signature and 500 when the repository fails; port `admin-access.test.ts` from Task 2.
- [ ] **Step 2:** Implement routes as thin plugins taking use cases as options. Keep `/api/v1/health`, `/openapi.json` and `/docs`. `src/index.ts` keeps its `fastify` import and builds settings, container and app. Bodies of `/api/auth/*` are passed to Better Auth unchanged.
- [ ] **Step 3:** Point scripts, fixtures and Bruno tooling to the new modules and delete the old code. No file outside `drizzle` refers to the deleted paths.
- [ ] **Step 4:** Update Bruno requests, assertions and the inventory for the new paths, statuses and problem codes. Add requests: learner denied `course-media`, learner denied deleting a course file, profile image set to a course key refused.
- [ ] **Step 5:** Add all of `services/api/src/**` to `REFACTORED_PATHS`. Enforce at least 80% coverage of `domain` and `application`. `npm run verify`, integration, Bruno integration and Bruno `core` pass. E2E is expected to fail until Task 16, because web still calls the old paths.
- [ ] **Step 6:** Commit `refactor(api)!: serve the new contract from clean architecture layers`.

### Task 16: Web uses the shared client

**Files:**
- Create in `apps/web/src/lib`: `api/browser.ts`, `api/server.ts`, `api/public-server.ts`, `api/error-message.ts`
- Modify: every caller of the old clients, `apps/web/src/proxy.ts`, `apps/web/src/messages/{en,vi}.json`, uploader, profile and course forms
- Delete: `apps/web/src/lib/{api,api-client,server-api-client,zodSchemas,types}.ts`, duplicate response types, fallback objects in `features/courses/api`

**Interfaces:**
- Produces: `browserApi: ApiClient`; `getServerApi(): Promise<ApiClient>` (forwards the request cookie); `publicApi: ApiClient` (never reads cookies or headers); `errorMessage(error: unknown, t: Translator): string`.

- [ ] **Step 1:** Failing tests: `errorMessage` has a translation in both languages for every `PROBLEM_CODES` value (table test) and a general fallback; `proxy` redirects a signed-out visitor from `/vi/admin` to `/vi/login` and lets a signed-in one pass; a failed course request throws instead of returning a made-up course or an empty list; a 401 while saving the profile shows the sign-in message and keeps typed values; the uploader sends `purpose` and `size`, and checks the limit before asking the API.
- [ ] **Step 2:** Implement. `src/lib` imports no feature. Forms build on contract schemas; password-confirm and slug helpers move to their features. Use `chapters`, `lessons` and `completed` in components, query functions and optimistic updates.
- [ ] **Step 3:** Update E2E: signed-out admin redirect, and avatar upload form validation.
- [ ] **Step 4:** All suites pass, E2E included. Commit `refactor(web): use the shared API client and problem codes`.

### Task 17: Web features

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
- [ ] **Step 3:** After each feature: unit tests and dependency-cruiser pass, then add it to `REFACTORED_PATHS`. After the last: E2E passes and `next build` shows no client bundle larger than in Task 16 by more than 5%.
- [ ] **Step 4:** Compare login, course list, course detail, lesson, profile, admin dashboard, course edit and user list with `main`, in both languages, light and dark, at 375 and 1280 pixels wide. Expected: no unintended difference.

### Task 18: Remove leftovers

**Files:**
- Delete: `packages/repo-checks/src/refactored-paths.mjs`, web tests under `tests/app/*-boundary.test.ts` whose rule a lint check now covers
- Modify: Biome, tsconfig and dependency-cruiser configs that read the list

- [ ] **Step 1:** List each boundary test with the check that replaces it. Keep any test without a replacement.
- [ ] **Step 2:** Delete `REFACTORED_PATHS`; the strict rules now cover everything. `git grep -nE "biome-ignore|@ts-ignore|as any"` finds only rule definitions and their fixtures.
- [ ] **Step 3:** All suites pass. Commit `refactor: apply strict rules to the whole repository`.

### Task 19: Cache Components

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

### Task 20: Partial Prefetching, project skills and documentation

**REQUIRED SUB-SKILL:** `next-partial-prefetching-adoption`.

**Files:**
- Modify: `apps/web/next.config.ts`, links that skill identifies, `README.md`, `AGENTS.md`, `docs/engineering-guide.md`, `docs/testing/*.md`
- Create: `.agents/skills/{new-api-use-case,new-web-feature}/SKILL.md` with links in `.claude/skills`, `services/api/.env.example`, `apps/web/.env.example`, `docs/release-runbook.md`

- [ ] **Step 1:** Enable `partialPrefetching` following the skill, with its tests. All suites pass. Commit `feat(web): enable partial prefetching`.
- [ ] **Step 2:** Use superpowers:writing-skills for the two project skills. `new-api-use-case` walks through contract, domain, port, use case, fake, adapter, container, route, client method and Bruno request, pointing to `complete-lesson`. `new-web-feature` points to `features/enrollments`. Both end with `npm run verify`. Try each with a fresh agent in a scratch worktree on a small made-up feature; it must pass `npm run verify` with no extra help. Discard the worktree.
- [ ] **Step 3:** `.env.example` files list every variable `Settings` and web `env.ts` read, with no real values. README covers setup, layout, commands and tests.
- [ ] **Step 4:** `docs/release-runbook.md` contains Tasks 21 and 22 as exact steps, plus rollback.
- [ ] **Step 5:** Final check: clean clone into a temporary folder, `npm ci`, `npm run verify`, all suites. Payment and storage Bruno suites run if the owner provides test keys; otherwise the report says they were not run. Compare with every "Done when" line in the spec. Commit `docs: document the refactored repository`.
- [ ] **Step 6:** Ask the owner for permission to push and open the pull request. CI must pass before Task 21.

### Task 21: Release 1 (owner runs or approves each step)

- [ ] **Step 1:** Owner checks that the live API project has every required variable name, by name only. Missing names are settled first.
- [ ] **Step 2:** Rehearse on a Neon branch or a copy the owner provides: run the migration, sign in with an existing account, open an enrolled lesson.
- [ ] **Step 3:** Run a read-only count of enrollments by status. If `Cancelled` rows exist, stop and agree on their unit.
- [ ] **Step 4:** Set Vercel root directories to `services/api` and `apps/web`, and the install and build commands from the README. Deploy previews of both and smoke-test them.
- [ ] **Step 5:** Back up the database, run the migration, deploy the API, then deploy web.
- [ ] **Step 6:** Smoke-test sign-in, course list and detail, an existing enrollment and lesson, avatar upload, one admin edit, and Stripe webhook delivery status in its dashboard.
- [ ] **Rollback:** redeploy the previous API and web versions. The migration only adds, so it stays.

### Task 22: Release 2, drop the old amount (starts only when the owner confirms release 1 is healthy)

**Files:**
- Create: two migrations in `services/api/drizzle`, `services/api/tests/integration/amount-minor-migration.test.ts`
- Modify: `services/api/src/infra/drizzle/{schema,enrollment-repository}.ts`, `services/api/src/domain/enrollments/money.ts`

- [ ] **Step 1:** Failing migration test: rows `(99, Pending, null)`, `(99, Pending, 5000)`, `(9900, Active, null)` and `(99, Cancelled, null)` all end with `amountMinor` 9900; the column becomes `NOT NULL`; `amount` becomes nullable.
- [ ] **Step 2:** Write the migration and make the repository use only `amountMinor`. Delete `storedAmountToCents`. All suites pass. Commit.
- [ ] **Step 3:** Owner: back up, migrate, deploy, and check that no new row has a null `amountMinor`. A checkout confirmed during the switch may fail once; Stripe's webhook retry completes it.
- [ ] **Step 4:** After the owner confirms, a last migration drops `amount`. Rehearse it on a copy first, because this step cannot be rolled back without the backup.

## Order and parallel work

Tasks 1 to 10 run in order. Tasks 11, 12 and 13 depend on 10; 12 also uses Task 11's `EnrollmentRepository` interface. Task 14 depends only on 9 and can run beside 10 to 13 in a separate worktree. Tasks 15 to 20 run in order.
