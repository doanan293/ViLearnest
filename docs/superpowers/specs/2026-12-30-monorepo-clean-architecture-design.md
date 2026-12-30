# Whole-repository refactor: monorepo layout, clean architecture, enforced rules

Date: 2026-12-30
Status: approved in chat; implementation plan in docs/superpowers/plans

Items marked **(proposed)** are the author's calls, not the owner's words. Everything else was
decided in chat.

## Intent

ViLearnest is mostly written by coding agents. Today, few rules stop an agent from putting code in
the wrong place or weakening types: there are no git hooks, no CI, and the backend mixes HTTP,
business rules, Drizzle and Stripe types. The owner likes how their
`uv-monorepo-template` works (`~/personal/resource/uv-monorepo-template` on this machine: short
`AGENTS.md`, one engineering guide, a named check for each rule) and wants the same quality here,
adapted to Node rather than copied. A React Native app will join this repository later.

## Goals

- One monorepo that can take a mobile app and more services without another restructure.
- API in Clean Architecture on Fastify; web stays feature-based.
- Every import rule and most code rules fail a command, so an agent sees its mistake.
- One source of truth for API request and response types, shared by API, web and later mobile.
- A thorough refactor: Bruno, web and the API contract change wherever that gives a better result.

## Non-goals

- Building the mobile app, or installing Expo packages.
- HLS, transcoding, a video worker, private video delivery. They get their own spec.
- Changing language or framework (Go, Rust and NestJS were considered or are out).
- New product features or a visual redesign. Pages look and behave the same, apart from caching and the fixes
  listed under "Defects fixed on the way".

## Must not happen

- Losing or corrupting users, passwords, linked social accounts, enrollments, payments or progress.
- Changing `/api/v1/webhooks/stripe` or the `/api/auth/*` paths. Stripe and the OAuth providers have
  them registered.
- Making a check pass by loosening it, skipping tests, or adding ignore comments.

## Approaches considered

| Choice | Options | Picked |
|---|---|---|
| Location | Keep `backend/`; or `services/api/` | `services/api/` (owner's pick): ready for more services |
| API structure | Layer first (`domain/`, `application/`, ...); or module first (`modules/courses/domain`, ...) | Layer first: same as the owner's template, and courses, enrollments and lessons share many rules, so modules would import each other. Trade-off: one feature spans several folders |
| Delivery | Several specs; or one | One spec and one plan (owner's pick) |

Common Fastify practice is plugins grouped by feature, often loaded with `@fastify/autoload`.
Fastify has no official clean architecture. The two fit together: Fastify plugins stay, but only in
the `api` layer, and everything inside that layer knows nothing about Fastify. Autoload is not used,
because explicit registration is easier for an agent and a type checker to follow **(proposed)**.

## Target layout

```
apps/
  web/                    # Next.js, was frontend/
  mobile/                 # later, not created now
services/
  api/                    # Fastify, was backend/
packages/
  contracts/              # Zod schemas and types of the HTTP API
  api-client/             # typed fetch client built on contracts
  tsconfig/               # shared strict compiler settings
bruno/                    # HTTP collections and tooling
docs/                     # engineering-guide.md, testing/, report/, presentation/
.github/                  # workflows, PR template, CONTRIBUTING.md
AGENTS.md  CLAUDE.md  biome.json  lefthook.yml  .dependency-cruiser.cjs
```

`apps/web` instead of `frontend` is **(proposed)**: a second client makes "frontend" ambiguous.
The package manager stays npm (owner's decision; pnpm was considered). npm lets code import a package
it does not declare, so dependency-cruiser rejects that instead, and a repository check requires one
version of each shared dependency across workspaces. npm workspaces are
`apps/*`, `services/*`, `packages/*` and `bruno`. Package names: `@vilearnest/web`,
`@vilearnest/api`, `@vilearnest/contracts`, `@vilearnest/api-client`, `@vilearnest/tsconfig`.
Move files with `git mv`, in commits that contain only the move and path fixes.

This replaces the "four root directories" rule in the current `AGENTS.md`. The rule that scripts
live with their owner stays.

## API: `services/api`

```
src/
  domain/<subdomain>/         # courses, enrollments, learning, users, storage
  application/<feature>/      # courses, enrollments, learning, profiles, storage, dashboard, accounts
  infra/<adapter>/            # drizzle, stripe, s3, better-auth, email, arcjet
  api/                        # app.ts, container.ts, errors.ts, auth.ts, routes/
  shared/                     # settings.ts, errors.ts, locale.ts
  index.ts                    # starts the server
scripts/                      # import-courses, apply-course-translations, ...
drizzle/                      # migrations, unchanged history
tests/                        # mirrors src/, plus integration/, support/, fakes/
```

The entry file stays `src/index.ts` and keeps importing `fastify`: Vercel detects it that way.

| Layer | Contains | May import |
|---|---|---|
| `domain` | Entities, business rules, ports (interfaces), domain errors | `shared` |
| `application` | Use cases | `domain`, `shared` |
| `infra` | Adapters that implement ports | `domain`, `shared`, SDKs, drivers |
| `api` | Routes, session guard, error mapping | `application`, `shared`, `domain` types, contracts; `infra` only from `container.ts` |
| `shared` | Settings, base errors, locale | Zod only |

Rules:

- `domain` and `application` never import Fastify, Drizzle, Stripe, AWS, better-auth or
  `@vilearnest/contracts`, and never read `process.env`. Routes map use-case results to contract
  types.
- One use case per file: a class with constructor-injected ports and one `execute` method.
  Pure rules are plain functions in `domain`.
- `application/<A>` does not import `application/<B>`; `infra/<A>` does not import `infra/<B>`.
  Exception: `infra/better-auth` uses the Drizzle client and schema through `container.ts`, which
  passes them in as arguments.
- `container.ts` builds every adapter and use case by hand, without a DI library. It takes settings
  and optional overrides, so tests can pass fakes. There is no module-level client, connection or
  settings object: `db`, `auth` and `aj` become factories.
- Routes are Fastify plugins that receive their use cases as plugin options, replacing the global
  `fastify.services` decorator.
- Multi-step writes that must be atomic stay inside one repository method, as they are now
  (reorder with row locks, enrollment activation).
- Permission checks live in use cases, which receive an `Actor` (`{ userId, role }`). The session
  guard in `api` only establishes who the actor is.
- Settings are parsed once with Zod at startup. In production these are required, and a missing one
  stops the start with its name: database URL, web and API URLs, Arcjet key and mode, Stripe key and
  webhook secret, S3 bucket, endpoint, region and credentials, Resend key, email sender, and both
  OAuth pairs **(proposed)**. Before release 1 the owner checks that the live API project has every
  name; a value found missing is discussed, not silently made optional. The current `mock-*`
  fallbacks are allowed only when `NODE_ENV` is `development` or `test`.

### Use cases

| Feature | Use cases |
|---|---|
| courses | `ListPublishedCourses`, `GetPublicCourse`, `ListAdminCourses`, `ListRecentCourses`, `GetAdminCourse`, `CreateCourse`, `UpdateCourse`, `DeleteCourse`, `CreateChapter`, `DeleteChapter`, `ReorderChapters`, `GetAdminLesson`, `CreateLesson`, `UpdateLesson`, `DeleteLesson`, `ReorderLessons` |
| enrollments | `StartEnrollment`, `ConfirmCheckout`, `HandlePaymentEvent`, `CheckEnrollment`, `ListEnrolledCourses` |
| learning | `GetCourseSidebar`, `GetLessonContent`, `CompleteLesson` |
| profiles | `GetProfile`, `UpdateProfile`, `ListUsers` |
| storage | `CreateUploadUrl`, `DeleteFile` |
| dashboard | `GetDashboardStats`, `GetEnrollmentStats` |
| accounts | `CheckEmailExists` |

Main ports: `CourseRepository`, `EnrollmentRepository`, `LessonProgressRepository`,
`UserRepository`, `ProfileRepository`, `DashboardReader`, `PaymentGateway` (create customer, create
checkout, get checkout, verify webhook event), `FileStorage`, `Clock`, `IdGenerator`. Stripe types
stop at `infra/stripe`.

### Better Auth

It stays the owner of sign-up, sign-in, OTP, OAuth, sessions and admin roles. Its configuration
moves to `infra/better-auth` as a factory; the `/api/auth/*` handler moves to an `api` route.
Table and column names, cookie names and the hashing setup do not change, so existing users stay
signed in. Its responses keep Better Auth's own format.

## Shared packages and mobile readiness

- `contracts`: Zod 4 schemas for each request, response and problem body, the inferred types, and
  shared enums and limits (levels, categories, field lengths). Imports only Zod.
- The API uses the schemas through `fastify-type-provider-zod` for validation, serialization and
  OpenAPI. This replaces all hand-written JSON schemas, including today's `anySchema` responses,
  which currently let any column through.
- `api-client`: `createApiClient({ baseUrl, fetch, getHeaders, credentials })` with one method per endpoint. It
  throws `ApiError` (`status`, `code`, `detail`). It uses no React, DOM, Next.js or Node API, so it
  runs in a browser, a Next.js server and React Native. It replaces `apps/web`'s `api-client.ts`,
  `api.ts` and `server-api-client.ts`; web keeps only thin browser and server factories.
- `credentials` is an option because the clients differ: the browser needs `include`, while Better
  Auth's Expo guide sends the stored cookie in a `Cookie` header with `omit`.
- Both packages compile to `dist` with type declarations, because Node on Vercel cannot be relied on
  to run TypeScript from a workspace package. Turborepo orders and caches builds **(proposed)**;
  it also skips work whose inputs did not change. Root `dev`, `build`, `test` and typecheck
  commands build them first, and so do the Vercel builds.
- Mobile sign-in later uses Better Auth's Expo plugin plus the app scheme in `trustedOrigins`. For
  that to be a small change now, trusted origins come from settings as a list, and use cases depend
  on `Actor`, never on cookies.
- UI components are not shared between web and mobile.
- Access to a course depends only on an active enrollment, never on Stripe. `PaymentGateway` and
  `HandlePaymentEvent` use provider-neutral types. This matters because the app stores generally
  require their own billing for digital courses, so mobile will probably add a second payment
  provider. No store billing is built now.
- This refactor is the cheap moment to break the API. Once a mobile app is published, old versions
  stay on phones, so `/api/v1` changes must then be backward compatible.

Topics for the later mobile spec, not built here: Expo with Expo Router and thin route files over
the same feature structure; store billing; Sign in with Apple or an equivalent if Google and GitHub
sign-in are offered; account deletion inside the app; one React version across web and mobile
(this refactor already moves web to React 19.3, which current React Native needs).

## HTTP contract

Rules for `/api/v1`, except the webhook:

- Errors are `application/problem+json`: `{ type, title, status, detail, code }`. Codes are stable
  `UPPER_SNAKE_CASE` strings defined in `contracts`, for example `COURSE_NOT_FOUND`.
- `400` malformed or unprocessable input, `401` no session, `403` not allowed, `404` not found,
  `409` conflict, `429` rate limited, `503` a provider is down, `500` anything else without detail.
- Success returns the resource itself, not `{ status, message }`. Create returns `201` with the
  resource, updates return `200` with the resource, and actions with nothing to return give `204`.
- Response names are clean: `chapters` (was `chapter`), `lessons`, `completed: boolean` on a lesson
  (was the `lessonProgess` array), `course` (was `Course`).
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
| `GET /api/auth/session` (custom route) | removed; callers use `GET /api/v1/auth/session` |

The webhook keeps its path and raw-body signature check. It answers `200 { received: true }`,
`400` for a bad signature or payload, and `500` for a failure on our side. Stripe retries both of
the last two, as it does now.

## Database

Table and column names stay, including the misspelled `LessonProgess`. The Drizzle schema exposes
correct TypeScript names over them. Existing migrations are not edited.

**Money in one unit.** `Enrollment.amount` holds dollars while pending and cents once active.

The domain works in cents from release 1. Until release 2, `amount` in its old meaning stays the
source of truth, because the old API may still update pending rows while release 1 is going live.

1. Release 1 migration: add nullable `amountMinor`. The repository writes both columns and reads
   cents derived from `amount`: `Active` rows are already cents, `Pending` and `Cancelled` rows are
   dollars. No code path writes `Cancelled` today, so a read-only query checks for such rows first.
2. Release 2 migration, after release 1 is verified live: recompute `amountMinor` for every row from
   `amount` (not only nulls), set it `NOT NULL`, and make `amount` nullable. The code then uses only
   `amountMinor`.
3. Final migration, once release 2 is live: drop `amount`.

`Course.price` stays in whole dollars. Converting to cents happens in one domain function.

**Indexes** **(proposed)**: add `Chapter(courseId)`, `Lesson(chapterId)` and
`Enrollment(courseId)`. PostgreSQL does not index foreign keys by itself.

## Web: `apps/web`

- Features: `auth`, `courses`, `course-admin`, `learning`, `enrollments`, `users`, `dashboard`. Each
  may have `api/`, `components/`, `hooks/`, `lib/` and an `index.ts`.
- `src/app` holds routing, layouts, metadata and data loading. Forms and large components now in
  `app/**/_components`, and code in `app/data`, move into their feature.
- Import direction: `app → features → components | hooks | lib | i18n`. `components/ui` imports no
  feature. Today `lib/api.ts` and `lib/server-api-client.ts` import from features; that ends.
- A feature is imported from outside only through its `index.ts`. Features may import each other
  that way, without cycles. Server-only exports use a separate `server.ts` entry with
  `import "server-only"`, so they do not leak into client bundles.
- Form schemas reuse limits and enums from `contracts`; form-only rules stay in the feature.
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

`AGENTS.md` stays short: what the repository is, commands to run before finishing, and a link to
`docs/engineering-guide.md`. `CLAUDE.md` contains only `@AGENTS.md`. Every rule in the guide ends
with the check that enforces it, or `[review]`, and a test verifies that each named check exists.
The root `AGENTS.md` and the guide together stay under 250 lines.

| Concern | Tool | Setting |
|---|---|---|
| Types | `tsc` | `strict`, `noUncheckedIndexedAccess`, `exactOptionalPropertyTypes`, `noImplicitOverride`, `noImplicitReturns`, `noFallthroughCasesInSwitch`, `noUnusedLocals`, `noUnusedParameters`, `verbatimModuleSyntax`. The web's `noImplicitAny: false` is removed. TypeScript 7.1 or later (7.0 lacks the API that dependency-cruiser needs) |
| Lint and format | Biome, one root config | Every enabled rule is an error, never a warning. 2 spaces, 100 columns, double quotes, semicolons everywhere **(proposed)** |
| Suspicious code | Biome | No `any`, no non-null `!`, no unused code, no floating or misused promises (Biome nursery rules, so the Biome version is pinned exactly), no `process.env` outside settings files, no `console` in `src`, no magic numbers in `domain` and `application` |
| Function size | Biome | Cognitive complexity at most 10; at most 40 lines in the API and packages, 80 in web for JSX |
| Imports | dependency-cruiser | Layer, feature, package and app boundaries; no cycles; no undeclared packages; type-only imports count too (`tsPreCompilationDeps`); production code cannot import tests or dev dependencies. Replaces `check-boundaries.mjs` |
| Dead code | Knip | Unused files, exports and dependencies |
| JSDoc | Small script using `oxc-parser`, so it does not depend on the changed TypeScript 7 API | Required on use cases, ports and exported functions of the API and packages. Says purpose, errors thrown and non-obvious behavior; does not repeat types |
| Escape hatches | Same script | Rejects `biome-ignore`, `@ts-ignore`, `@ts-nocheck`, `@ts-expect-error` and `as any` in source. Tests may use `@ts-expect-error` |
| Secrets | gitleaks | Staged changes on commit, PR commits in CI |

Boundary rules must have tests with small bad examples that prove each one fails.

Naming: files are kebab-case, except React component files, which are PascalCase; classes are
nouns, functions are verbs, booleans start with `is`, `has` or `can`. "Reuse before writing" and the
library-choice criteria are copied from the template's `docs/engineering-guide.md`: use what the
repository has, then the language or framework, then a popular maintained library (at least 5,000
GitHub stars or 100,000 weekly downloads, a release in the last 12 months, a compatible licence),
and only then new code.

**Hooks (Lefthook).** Pre-commit: Biome on staged files, gitleaks, dependency-cruiser.
Commit message: Conventional Commits. Pre-push: typecheck and unit tests. Lefthook replaces the
Python `pre-commit` tool so that `npm install` is enough to set it up.

**One command:** `npm run verify` runs all static checks, typechecks and unit tests. Agents run it
before saying a task is done.

**CI (GitHub Actions)** on PRs and pushes to `main`: `verify`, API integration tests with a
PostgreSQL service, browser E2E, and gitleaks. CI needs no real provider secrets. Bruno suites that
need a running API or real Stripe and S3 test keys stay local, and the PR template asks for their
result.

## Agent rules and skills

Rules load only where they apply, so an agent's context stays small:

| File | Holds |
|---|---|
| `AGENTS.md` (root) | Repository map, `npm run verify`, git rules, link to the guide |
| `docs/engineering-guide.md` | Rules for all code, each with its check |
| `services/api/AGENTS.md`, `apps/web/AGENTS.md`, `packages/AGENTS.md` | Short local rules and one good example to copy |
| `CLAUDE.md` beside each `AGENTS.md` | Only `@AGENTS.md`, so Claude Code and other agents read the same text |

Skills live in `.agents/skills`, with links in `.claude/skills`, and are committed with
`skills-lock.json`. They are third-party text, so Biome, Knip and JSDoc checks skip that folder and
updates are reviewed like dependencies.

- Always relevant to web work: `vercel-react-best-practices`, `vercel-composition-patterns`,
  `next-dev-loop`, `ui-ux-pro-max`.
- For the caching step: the four Cache Components and Partial Prefetching skills.
- On demand: `next-performance`, `next-bundle-optimizer`, `vercel-react-view-transitions`.
- For the later mobile app: `vercel-react-native-skills`.

**When a skill and the engineering guide disagree, the guide wins.** Known cases:

- The React skill says to avoid barrel files. A feature's `index.ts` stays, because it is the
  boundary the import check enforces, but it has only named exports, never `export *`, and
  server-only code goes through `server.ts`. Inside a feature, files import each other directly.
- The React skill suggests SWR and module-level caches. This project uses TanStack Query, and the
  API allows no module-level state.

Two project skills are written once the new structure is real **(proposed)**: `new-api-use-case` and
`new-web-feature`. Each lists the files to create, points to an existing example, and ends with
`npm run verify`. They are the repository's "template" for adding features.

## Dependency upgrades

Every direct dependency moves to its latest stable version, and unused ones are removed instead of
upgraded. On 2026-12-30, 61 entries were minor or patch updates and 20 were major ones.

- Minor and patch updates go together. Each major update, or tightly linked group, is its own
  commit after reading its migration guide, with all suites green before the next one.
- Major updates that need the most care: `stripe` 22 to 23 (payments; its pinned API version is
  reviewed too), `postgres` 3 to 4 (database driver), `@tanstack/react-table` 8 to 9, `recharts` 2 to
  3, `react-dropzone` 14 to 20, `@hookform/resolvers` 5 to 7. Better Auth 1.6 to 1.7 is minor by
  number but gets the same care: existing sessions and passwords must still work.
- `@types/node` follows the runtime major, Node 24, not the newest release. Node 24 is set in
  `engines` and `.nvmrc`, matching the Vercel project.
- React moves to 19.3, which is also what current React Native requires.
- If the latest version of a package does not work with another one, use the newest version that
  does and record the reason in the engineering guide. No forced installs.
- Versions are exact in `package.json`, and Renovate or Dependabot proposes later updates
  **(proposed)**.

## Tests

- Jest stays the only unit and integration runner, for one stack across API, web, Bruno tooling,
  packages and later mobile (Expo's test preset is built on Jest). `@swc/jest` replaces `ts-jest`,
  which does not support TypeScript 7. Vitest was considered: it handles ES modules without Node's
  `--experimental-vm-modules` flag, but it would mean rewriting about 40 test files and probably
  running two test tools once mobile exists.
- SWC does not check types, so tests are typechecked by `tsc` as part of `verify`. The runner change
  is its own step: the same tests must pass before and after, with the same test count.
- Unit tests cover every use case and domain rule with fakes from `tests/fakes`, not mocks of
  modules. Coverage of `domain` and `application` is at least 80%, enforced.
- Existing PostgreSQL integration tests are kept and adapted. API route tests use `app.inject`.
- Contract tests check that every route has request and response schemas and an error list.
- Bruno collections, helper, coverage inventory and docs move to the new endpoints and paths.
- Before refactoring, tests are added for flows not covered today that this work changes: storage
  permissions and the admin route guard. The webhook already has unit and integration tests; they are
  extended for the `400`/`500` split.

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
3. **`POST /auth/email-exists` is outside the rate limit.** It gets the same Arcjet protection as
   `/api/auth/*`.
4. **Mixed money units**, described above.
5. **A failed API call shows a made-up course.** The web's `getIndividualCourse` returns "Fallback
   Course Title" at $99 when the API is unreachable, and the course list turns errors into an empty
   list. Both must show the existing error page instead. The admin fallbacks are removed too.

## Delivery

One plan, in this order. After every step the repository builds, and `verify` passes for the
checks that exist at that point.

1. Clean install and a recorded baseline of all suites. `npm run check` currently fails on this
   machine because Biome is not installed.
2. Missing safety tests.
3. Replace `ts-jest` with `@swc/jest`, upgrade all dependencies, then upgrade to TypeScript 7. Vercel's Node builder has an open issue
   with TypeScript 7 (vercel/vercel#17846), with `typeRoots` reported as a workaround. A local
   `vercel build` of the API, or a preview deployment the owner approves, must work before this
   step counts as done. If it cannot be made to work, the API is bundled with esbuild before deploy.
   Then move folders, fix paths, scripts and docs.
4. Tooling, rules, hooks and CI. A rule the old code breaks is limited to finished folders and is
   extended as each later step lands. No baseline or ignore list remains at the end.
5. `contracts`, `api-client`, the API refactor, the new HTTP contract, and matching Bruno and web
   calls.
6. Web refactor, then Cache Components, then Partial Prefetching.
7. Final docs, all suites, release 1, then release 2.

Work happens on one branch. The agent may commit there once the owner approves the plan; pushing and
opening the pull request wait for the owner's word **(proposed)**. The agent never touches
production: the owner runs or explicitly approves each backup, migration and deploy. Release 2 is a
separate stage of the same plan that starts only after the owner confirms release 1 is healthy.

### Release

API and web are separate Vercel projects, so old web may briefly call the new API. The owner
accepts breaking the API contract, so there is no compatibility layer; a short interruption is
expected **(proposed)**. Order: back up the database, run the migration, deploy the API, deploy web,
then smoke-test sign-in, course view, checkout confirmation and lesson access.

Manual steps for the owner: set the Vercel root directories to `services/api` and `apps/web`,
update the install and build commands to run from the repository root, and copy local `.env` files.
`.env.example` files are added for each app; environment variable names do not change.

## Done when

- `npm run verify` and CI pass with no ignore comments and no relaxed rules.
- Integration, E2E and Bruno core pass. Payment and storage suites pass with test keys, or the
  report says they were not run.
- Existing accounts can sign in and existing enrollments still open their lessons, checked against
  a copy of the production database that the owner provides, or by the owner after release if they
  prefer not to make a copy.
- The refactor counts as done after release 1. Dropping `amount` finishes in release 2.
- `backend/`, `frontend/`, the old API clients and `check-boundaries.mjs` are gone.
- An empty Expo app could import `@vilearnest/api-client` without changes to the package.

## Left to the builder

File splits inside a feature, problem `code` names, the internal shape of
ports and Jest configuration.
