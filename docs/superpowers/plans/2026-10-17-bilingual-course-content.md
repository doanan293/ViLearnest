# Bilingual Course Content Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Store course, chapter and lesson text in English and Vietnamese, and serve each page in its URL language, falling back to the other language when a field is empty.

**Architecture:** Each translatable column gets an `En` and a `Vi` column. One pure backend module resolves a row to the existing public shape for a requested locale, so public API responses and display components keep their shape. Admin APIs and forms work on both languages. A reviewed JSON file plus a script fills translations for the five live courses.

**Tech Stack:** Fastify 5, Drizzle ORM + drizzle-kit, PostgreSQL, Jest; Next.js 16, React 19, next-intl, TanStack Query, zod, TipTap; Bruno CLI.

**Spec:** `docs/superpowers/specs/2026-10-17-bilingual-course-content-design.md`

## Global Constraints

- Locales are exactly `"en"` and `"vi"`. The default and fallback for an unknown value is `"en"`.
- Column names: `titleEn`, `titleVi`, `smallDescriptionEn`, `smallDescriptionVi`, `descriptionEn`, `descriptionVi`. Chapters have only the title pair. Lessons have the title and description pairs.
- Each `Course`, `Chapter` and `Lesson` row must have a title in at least one language: `coalesce("titleEn","titleVi") is not null`.
- Public read responses keep the field names `title`, `smallDescription` and `description`.
- Descriptions remain TipTap JSON strings.
- The slug is shared by both languages. It is generated from `titleEn`, or from `titleVi` when there is no English title.
- Never connect to the Neon database in `backend/.env`. Commands:
  - Integration tests run with `TEST_DATABASE_URL=postgres://postgres:local@localhost:5440/vilearnest_test`.
  - Local manual runs use `DATABASE_URL=postgres://postgres:local@localhost:5440/vilearnest`.
- Run every command inside WSL: `wsl.exe -d Ubuntu -- bash -lc 'source ~/.nvm/nvm.sh; cd ~/personal/vilearnest && …'`.
- `docs/superpowers` is gitignored. Do not commit plan or spec files.

## Review Focus

1. Mixed-language rows from the migration: a course with an English title and a Vietnamese short description must keep both, each in its own language column. Test owner: Task 2.
2. Both languages empty for a nullable field, such as a lesson description, must resolve to `null` and must not crash `JSON.parse` in the renderers. Test owner: Task 1 (resolver); Task 6 renderer guard.
3. A locale switch on the client must not show a cached response from the other locale. Test owner: Task 6 (query keys contain the locale).
4. An admin who fills only the VI tab must be able to save, and the slug must come from the Vietnamese title. Test owner: Task 7.
5. An admin update that sends only one language must not erase the other language's text. Test owner: Task 4. Updates write exactly what the form sends, and the form always sends both.

---

### Task 1: Locale resolver module

**Files:**
- Create: `backend/src/lib/localize.ts`
- Test: `backend/tests/unit/localize.test.ts`

**Interfaces:**
- Produces:
  - `type Locale = "en" | "vi"`
  - `parseLocale(value: unknown): Locale`
  - `pickText(row: Record<string, unknown>, field: "title" | "smallDescription" | "description", locale: Locale): string | null`
  - `localizeCourse<T extends CourseTextColumns>(row: T, locale: Locale): Omit<T, keyof CourseTextColumns> & { title: string; smallDescription: string | null; description: string | null }`
  - `localizeChapter` and `localizeLesson` follow the same pattern. Chapter maps the title only. Lesson maps the title and description.
  - `CourseTextColumns`, `ChapterTextColumns` and `LessonTextColumns` are the per-language column sets as `string | null`.

- [ ] **Step 1: Write failing tests**, one `it` per case:
  - `parseLocale("vi") === "vi"`; `parseLocale("fr") === "en"`; `parseLocale(undefined) === "en"`.
  - `pickText({titleEn:"A", titleVi:"B"}, "title", "vi") === "B"`.
  - Fallback works in both directions: an empty `Vi` returns the `En` value, and an empty `En` returns the `Vi` value. Treat `""` as empty.
  - Both values null returns `null`.
  - `localizeCourse` returns `title`, `smallDescription` and `description`. It has no `titleEn` or `titleVi` keys, and it keeps the other keys (`id`, `slug`, `price`) unchanged.
- [ ] **Step 2: Run** `cd backend && npx jest tests/unit/localize.test.ts`. Expected: FAIL, because the module is not found.
- [ ] **Step 3: Implement `backend/src/lib/localize.ts`** with the interfaces above and no I/O.
- [ ] **Step 4: Run the same command.** Expected: PASS.
- [ ] **Step 5: Commit:** `feat(backend): add bilingual text resolver`.

### Task 2: Schema and migration 0006

**Files:**
- Modify: `backend/src/db/schema.ts`:
  - Course l.125-152: replace `title`, `smallDescription` and `description` with the six columns.
  - Chapter l.154: `titleEn` and `titleVi`.
  - Lesson l.165: `titleEn`, `titleVi`, `descriptionEn` and `descriptionVi`.
  - Add a `check()` constraint to each of the three tables.
- Create: `backend/drizzle/0006_bilingual_content.sql`, and add the entry to `backend/drizzle/meta/_journal.json`.
- Test: `backend/tests/integration/bilingual-migration.test.ts`. Follow the pattern of `backend/tests/unit/enrollment-migration.test.ts` for how SQL files are loaded.

**Interfaces:**
- Produces: the Drizzle table columns `course.titleEn` … `lesson.descriptionVi`, which Tasks 3, 4 and 8 use.

- [ ] **Step 1: Write the failing integration test.**
  - Setup: on the test database, apply migrations 0000-0005. Insert:
    - A course with title "AI Fast" and smallDescription "Khóa học gồm các bài học".
    - A chapter titled "Chương 1: Claude Code cơ bản".
    - A lesson titled "The CLAUDE.md file" with a null description.
  - Apply 0006, then assert:
    - `course.titleEn = 'AI Fast'` and `course.titleVi` is null.
    - `course.smallDescriptionVi = 'Khóa học gồm các bài học'` and `course.smallDescriptionEn` is null.
    - `chapter.titleVi` is set and `chapter.titleEn` is null.
    - `lesson.titleEn` is set and both lesson description columns are null.
    - The columns `title`, `smallDescription` and `description` no longer exist.
    - Inserting a chapter with both titles null fails with a check-violation error.
- [ ] **Step 2: Create the test database and run the test.**
  - `docker start vilearnest-local-pg`
  - `docker exec vilearnest-local-pg createdb -U postgres vilearnest_test || true`
  - `TEST_DATABASE_URL=postgres://postgres:local@localhost:5440/vilearnest_test npx jest -c jest.integration.config.mjs tests/integration/bilingual-migration.test.ts`
  - Expected: FAIL, because the file 0006 does not exist.
- [ ] **Step 3: Write the migration.**
  1. Edit `schema.ts`.
  2. Run `npx drizzle-kit generate --name bilingual_content` to produce the column changes and the snapshot.
  3. Hand-edit the SQL so that, before the drops, each old value is copied with a Vietnamese-letter test:

     ```sql
     -- one UPDATE per table; same pattern for every text column
     UPDATE "Course" SET
       "titleVi" = CASE WHEN title ~* '[ăâđêôơưàáạảãằắặẳẵầấậẩẫèéẹẻẽềếệểễìíịỉĩòóọỏõồốộổỗờớợởỡùúụủũừứựửữỳýỵỷỹ]' THEN title END,
       "titleEn" = CASE WHEN title ~* '[ăâđêôơưàáạảãằắặẳẵầấậẩẫèéẹẻẽềếệểễìíịỉĩòóọỏõồốộổỗờớợởỡùúụủũừứựửữỳýỵỷỹ]' THEN NULL ELSE title END;
     ```

     For description JSON columns, run the same test on the raw JSON string.
  4. Add the CHECK constraints last.
- [ ] **Step 4: Run the Step 2 command again.** Expected: PASS. Then run `npx drizzle-kit check`. Expected: no drift.
- [ ] **Step 5: Commit:** `feat(db): split course text into English and Vietnamese columns`.

### Task 3: Public read APIs take a locale

**Files:**
- Modify:
  - `backend/src/db/repository/courseRepository.ts`: column picks at l.11-15 and l.55-73, and `listPublishedCourses` at l.28. Select the per-language columns.
  - `backend/src/services/courseService.ts`: `listPublishedCourses` l.39, `getCourseBySlug` l.43, `getSidebarData` l.51 and `getLessonContent` l.65. Add the enrolled-courses list as well.
  - `backend/src/controllers/api/v1/courseController.ts`
  - `backend/src/routes/api/v1/courses.routes.ts`: l.46, 56, 67, 83 and 99. Add `querystring: { type: "object", properties: { locale: { type: "string", enum: ["en","vi"] } } }`.
- Test: `backend/tests/unit/course-service.test.ts`, and the fixtures in `backend/tests/support/lmsRows.ts` l.65-110.

**Interfaces:**
- Consumes: `parseLocale` and `localizeCourse`/`localizeChapter`/`localizeLesson` from Task 1.
- Produces: service methods gain a trailing `locale: Locale` parameter:
  - `listPublishedCourses(locale)`
  - `getCourseBySlug(slug, locale)`
  - `getSidebarData(slug, userId, locale)`
  - `getLessonContent(lessonId, userId, locale)`
  - `listEnrolledCourses(userId, locale)`

  The response objects have the same fields as today.

- [ ] **Step 1: Update the fixtures** in `lmsRows.ts` to the new columns: English title, with a Vietnamese title on one course. **Add failing tests:**
  - `getCourseBySlug(slug,"vi")` returns the Vietnamese title.
  - With `"en"`, it returns the English title.
  - When the course has only `titleVi`, `"en"` falls back to it.
  - Chapter and lesson titles in `getSidebarData` follow the requested locale.
- [ ] **Step 2: Run** `npx jest tests/unit/course-service.test.ts`. Expected: FAIL.
- [ ] **Step 3: Implement.** The controller reads `parseLocale(request.query.locale)` and passes it to the service. The service localizes the rows just before returning them.
- [ ] **Step 4: Run** `npx jest` (all backend unit tests). Expected: PASS.
- [ ] **Step 5: Commit:** `feat(api): serve course content in the requested locale`.

### Task 4: Admin APIs carry both languages; Stripe name localized

**Files:**
- Modify:
  - `backend/src/routes/schemas.ts`: `courseCreateBodySchema` l.31-58 and `courseSummarySchema` l.60-96, plus the chapter and lesson body schemas.
  - `backend/src/routes/api/v1/admin.routes.ts`
  - `backend/src/controllers/api/v1/adminController.ts`
  - `backend/src/services/courseService.ts`:
    - `CourseInput` l.14-25
    - `createCourse` l.233 and `updateCourse` l.245
    - `createChapter` l.263
    - `createLesson` l.297 and `updateLesson` l.317
    - the Stripe name at l.147 inside `enroll` l.88
  - The courses route for enroll: add an optional `locale` to the body.
- Test: `backend/tests/unit/course-service.test.ts`

**Interfaces:**
- Produces:
  - Body shape for `CourseInput`: `{ titleEn, titleVi, smallDescriptionEn, smallDescriptionVi, descriptionEn, descriptionVi, fileKey, price, duration, level, category, slug, status }`. The text fields are `string | null`.
  - `createChapter(courseId, { nameEn, nameVi })`.
  - `createLesson(chapterId, { nameEn, nameVi })`.
  - `updateLesson(id, { nameEn, nameVi, descriptionEn, descriptionVi, thumbnailKey, videoKey })`. Keep the other existing fields.
  - `enroll(courseId, user, locale)`.
  - The admin GET responses include the six course columns. Their list items also include a resolved `title`, using `locale` from the query and defaulting to `en`.
  - The JSON schemas use `anyOf` to require `titleEn` or `titleVi`: `[{required:["titleEn"]},{required:["titleVi"]}]`. Values must be non-empty strings.

- [ ] **Step 1: Write failing tests:**
  - `createCourse` with only `titleVi` stores `titleEn: null`.
  - `updateCourse` with both languages writes both.
  - `createChapter` with `{nameEn:null,nameVi:"Chương 1"}` stores `titleVi`.
  - `enroll(…, "vi")` passes the Vietnamese title to the mocked `stripe.checkout.sessions.create` as `product_data.name`.
  - The route schema rejects a body with neither title. Test it through `app.inject` if `tests/unit/app.test.ts` already builds the app that way; otherwise test it at the service validation layer.
- [ ] **Step 2: Run** `npx jest tests/unit`. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** `npx jest`, `npm run check` and `npx tsc --noEmit` in `backend`. Expected: all pass.
- [ ] **Step 5: Commit:** `feat(api): admin course CRUD in English and Vietnamese`.

### Task 5: Integration tests, e2e fixtures and Bruno

**Files:**
- Modify:
  - `backend/tests/support/e2e-fixtures.ts`
  - `backend/tests/integration/course-access.test.ts` and `course-ordering.test.ts`
  - `bruno/05-admin-courses/03-create-course.bru`, `07-update-course.bru`, `08-read-updated-course.bru`, `09`-`15`, `32`, `33` and `80-AUTH-anonymous-post/put`
  - `bruno/tooling/fixtures/fixtures.ts`
- Create: `bruno/04-public-courses/12-PUBLIC-detail-vi.bru`
- Test: these files themselves.

**Interfaces:**
- Consumes: the body shapes from Task 4 and the `locale` query from Task 3.

- [ ] **Step 1: Update the fixtures and integration tests** to the new columns. Add an assertion in `course-access.test.ts` that the lesson content for `locale=vi` returns the Vietnamese lesson title.
- [ ] **Step 2: Run** `TEST_DATABASE_URL=postgres://postgres:local@localhost:5440/vilearnest_test npm run test:integration` from the repo root. Expected: PASS.
- [ ] **Step 3: Update the Bruno files.** Request bodies send the per-language fields. `08` asserts `titleEn`. The new `12-PUBLIC-detail-vi.bru` requests `?locale=vi` and asserts that `res.body.title` equals the seeded Vietnamese title.
- [ ] **Step 4: Run** `npm run check:bruno && npm run build:bruno && npm run test:bruno:tooling`. Expected: PASS. Do NOT run `test:api*`, because they target the database in `backend/.env`.
- [ ] **Step 5: Commit:** `test: move fixtures and Bruno collections to bilingual fields`.

### Task 6: Frontend data layer sends the locale

**Files:**
- Modify:
  - `frontend/src/lib/api.ts` l.115-132 (public course calls and `enroll`)
  - `frontend/src/lib/server-api-client.ts` l.101-130
  - `frontend/src/lib/query-keys.ts`
  - `frontend/src/features/courses/hooks/use-course-player-query.ts` and `use-enrollment-mutations.ts`
  - the callers that build these keys or call these functions (use `grep -rn "queryKeys.courses\|queryKeys.dashboard\|api.courses\." src`)
  - `frontend/src/components/rich-text-editor/RenderDescription.tsx`: render nothing when `json` is null
- Test:
  - `frontend/tests/lib/query-keys.test.ts`
  - `frontend/tests/lib/server-api-client.test.ts`
  - `frontend/tests/features/courses/*`
  - `frontend/tests/app/public-course-seo-boundary.test.ts`

**Interfaces:**
- Consumes: the `?locale=` query parameter and the `enroll` body `locale` from Tasks 3 and 4.
- Produces:
  - `type Locale = "en" | "vi"` in `frontend/src/i18n/pathname.ts`, or reuse the existing locale type if there is one.
  - Query keys:
    - `queryKeys.courses.publicList(locale)` and `publicDetail(slug, locale)`
    - `queryKeys.dashboard.enrolledCourses(locale)`, `availableCourses(locale)`, `courseSidebar(slug, locale)` and `lessonContent(lessonId, locale)`
  - Each of these keys ends with the locale.
  - `api.courses.getSidebarData(slug, locale)` and the other public read functions take `locale` as their last argument.
  - Server-side calls take `locale` from `getLocale()`. Client hooks take it from `useLocale()`.
  - `enrollmentStatus` stays locale-free.

- [ ] **Step 1: Write failing tests:**
  - `queryKeys.dashboard.courseSidebar("ai-fast","vi")` deep-equals `["dashboard","courseSidebar","ai-fast","vi"]`.
  - `server-api-client` calls `/api/v1/courses/by-slug/ai-fast?locale=vi` for locale `vi`.
  - `RenderDescription` with `json={null}` renders nothing.
- [ ] **Step 2: Run** `cd frontend && npx jest tests/lib tests/features/courses`. Expected: FAIL.
- [ ] **Step 3: Implement**, and update every caller until `npx tsc --noEmit -p tsconfig.json` is clean.
- [ ] **Step 4: Run** `npx jest` and `npx biome check src tests`. Expected: PASS.
- [ ] **Step 5: Commit:** `feat(frontend): request course content in the page locale`.

### Task 7: Admin forms with EN | VI tabs; translated level and category

**Files:**
- Create: `frontend/src/components/admin/LocaleTabs.tsx`
- Modify:
  - `frontend/src/lib/zodSchemas.ts`: `courseSchema` l.24, `chapterSchema` l.48 and `lessonSchema` l.56.
  - `frontend/src/app/[locale]/admin/courses/create/page.tsx` (l.90-143) and `.../[courseId]/edit/_components/EditCourseForm.tsx` (l.41-132).
  - `NewChapterModal.tsx`, `NewLessonModal.tsx` and `CourseStructure.tsx`.
  - `[chapterId]/[lessonId]/_components/LessonForm.tsx` (l.85-103).
  - `AdminCourseCard.tsx` and `AdminRecentCoursesSection.tsx`.
  - `frontend/src/messages/en.json` and `vi.json`: add `courses.levels.{Beginner,Intermediate,Advanced}`, plus `courses.categories.*` for the category values used by the five courses and the admin category list.
  - The level and category badges in `courses/[slug]/page.tsx` and `PublicCourseCard.tsx`.
- Test: `frontend/tests/components/admin/LocaleTabs.test.tsx`, `frontend/tests/lib/zod-schemas.test.ts` (create it if missing), and the existing admin form tests under `frontend/tests/components`.

**Interfaces:**
- Consumes: the admin body shapes from Task 4.
- Produces:
  - `LocaleTabs({ value, onChange, hasContent }: { value: Locale; onChange(l: Locale): void; hasContent: Record<Locale, boolean> })`. It shows a dot next to the tab label when that language has content.
  - `slugSource(titleEn?: string|null, titleVi?: string|null): string`, exported from `zodSchemas.ts`.

- [ ] **Step 1: Write failing tests:**
  - `courseSchema` accepts `{titleVi:"Khóa A", titleEn:""}` and rejects a course with both titles empty. The error path is `["titleEn"]`.
  - `slugSource("", "Khóa học AI")` returns `"Khóa học AI"`, and `slugSource("AI course","Khóa")` returns `"AI course"`.
  - `LocaleTabs` calls `onChange("vi")` when the VI tab is clicked.
  - The edit form submits both `titleEn` and `titleVi` after the admin edits only the VI tab, and the EN value is preserved.
- [ ] **Step 2: Run** `npx jest tests/components tests/lib`. Expected: FAIL.
- [ ] **Step 3: Implement.** Keep a single react-hook-form instance holding both languages. The tab only switches which inputs are visible. Use one TipTap editor per language, mounted on demand.
- [ ] **Step 4: Run** `npx jest`, `npx biome check src tests` and `npx tsc --noEmit -p tsconfig.json`. Expected: PASS.
- [ ] **Step 5: Commit:** `feat(admin): edit course content in English and Vietnamese`.

### Task 8: Bilingual seed manifests and import script

**Files:**
- Modify:
  - `backend/src/scripts/import-courses.ts`: the `CHAPTERS_MAPPING` at l.50-73 becomes `{en, vi}`, the fallback at l.312, and the inserts at l.392-409.
  - `sample-courses/*/manifest.json`
- Create: `sample-courses/*/course.vi.md` where a Vietnamese body exists. The current `course.md` bodies are Vietnamese, so move that text to `course.vi.md` and write the English text in `course.md`.
- Test: `backend/tests/unit/import-courses.test.ts`

**Interfaces:**
- Consumes: the schema columns from Task 2.
- Produces: manifest fields `title`, `smallDescription`, chapter `title` and lesson `title`, each as `{ "en": string, "vi": string }`, plus an optional `descriptionMarkdownPathVi`.

- [ ] **Step 1: Write a failing test.** Importing a manifest with `title:{en:"AI Fast",vi:"AI Fast"}` and a chapter `{en:"Chapter 1: Claude Code basics", vi:"Chương 1: Claude Code cơ bản"}` must produce insert values with `titleEn` and `titleVi`. Use the test's existing mocking approach.
- [ ] **Step 2: Run** `npx jest tests/unit/import-courses.test.ts`. Expected: FAIL.
- [ ] **Step 3: Implement**, and convert the five manifests. The English and Vietnamese text must match `backend/scripts/course-translations.json` from Task 9, so write that file first or in the same sitting.
- [ ] **Step 4: Run** `npx jest`. Expected: PASS.
- [ ] **Step 5: Commit:** `feat(import): bilingual sample course manifests`.

### Task 9: Translations for the live courses and the apply script

**Files:**
- Create:
  - `backend/scripts/course-translations.json`
  - `backend/scripts/apply-course-translations.ts`
  - `backend/tests/unit/apply-course-translations.test.ts`
- Modify: `backend/package.json`. Add the script `"db:apply-translations": "tsx --env-file=.env scripts/apply-course-translations.ts"`.

**Interfaces:**
- Produces:
  - The JSON shape is `{ [slug]: { course: {titleEn,titleVi,smallDescriptionEn,smallDescriptionVi,descriptionEn,descriptionVi}, chapters: { [position]: {titleEn,titleVi} }, lessons: { "<chapterPos>.<lessonPos>": {titleEn,titleVi} } } }`. Descriptions are TipTap JSON strings.
  - `planTranslations(db, data, { overwrite }): Promise<Change[]>`, where `Change = { table, id, column, from, to }`.
  - `applyTranslations(db, changes)`, which runs inside one transaction.
  - CLI flags: `--dry-run` and `--overwrite`.

- [ ] **Step 1: Write failing tests**, using a fake db with in-memory rows:
  - An empty `titleVi` gets planned.
  - A filled `titleVi` is skipped without `--overwrite` and planned with it.
  - An unknown slug or position throws an error that names it.
- [ ] **Step 2: Run** `npx jest tests/unit/apply-course-translations.test.ts`. Expected: FAIL.
- [ ] **Step 3: Implement the script.**
- [ ] **Step 4: Write the translations.**
  1. Copy the current text of the five courses from the local copy: `docker exec vilearnest-local-pg psql -U postgres -d vilearnest -c '…'`. If the local copy is older than migration 0006, refresh it first with `pg_dump` from Neon into the container (read-only on Neon).
  2. Write natural English and Vietnamese for every course field and chapter title.
  3. Lesson titles are English video titles. Keep them in `titleEn`, and add a short Vietnamese `titleVi`.
- [ ] **Step 5: Verify locally.**
  - Apply migration 0006 to the local `vilearnest` database.
  - Run `DATABASE_URL=postgres://postgres:local@localhost:5440/vilearnest npx tsx scripts/apply-course-translations.ts --dry-run`. Expected: a list of changes, and the database is unchanged.
  - Run it again without `--dry-run`, then run the dry run once more. Expected: 0 changes.
- [ ] **Step 6: Run** `npx jest`. Expected: PASS.
- [ ] **Step 7: Commit:** `feat(data): reviewed translations for the live courses`.

### Task 10: End-to-end check in both locales

**Files:**
- Modify: `frontend/tests/e2e/learning.e2e.ts` and any e2e helper that seeds course text.
- Create: none.

- [ ] **Step 1: Run** the full suites:
  - From the repo root: `npm run test:unit` and `npm run check:all`.
  - In both `backend` and `frontend`: `npx tsc --noEmit`.
  - `TEST_DATABASE_URL=… npm run test:integration`

  Expected: everything passes. The only exception is the existing `@t3-oss/env-nextjs` resolution error in `frontend/tsconfig.jest.json`, which was there before this work.
- [ ] **Step 2: Run the app locally** with `DATABASE_URL=postgres://postgres:local@localhost:5440/vilearnest` against the translated local database. With Playwright and the existing local test admin, screenshot these pages in both `/en` and `/vi`: home, the course list, `courses/ai-fast`, the dashboard, a lesson in the player, and admin edit for ai-fast. Expected:
  - `/en` shows no Vietnamese course text.
  - `/vi` shows Vietnamese course, chapter and lesson titles.
  - The level and category badges are translated.
- [ ] **Step 3: Update `learning.e2e.ts`** for the new fixtures, and run `npm run test:e2e` against the local servers. Expected: PASS.
- [ ] **Step 4: Commit:** `test(e2e): cover course content in both locales`.
- [ ] **Step 5: Hand the rollout commands to the user.** The user runs them, because writes to production are blocked for Claude.
  1. Back up Neon: `pg_dump "$NEON_URL" > ~/personal/vilearnest-backups/pre-0006.sql`.
  2. Apply migration 0006 with `npm run db:migrate --workspace=@vilearnest/backend`.
  3. Merge the branch and let Vercel deploy the backend and frontend together.
  4. Fill the translations: `npm run db:apply-translations --workspace=@vilearnest/backend -- --dry-run`, then run it again without `--dry-run`.
