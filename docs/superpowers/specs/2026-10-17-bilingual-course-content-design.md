# Bilingual course content (English and Vietnamese)

Date: 2026-10-17
Status: design approved in chat, awaiting spec review

## Problem

The site is localized with next-intl (`/en`, `/vi`), but course content is stored once per field. The "AI Fast" course was written in Vietnamese, so `/en/courses/ai-fast` shows a Vietnamese description, and chapter titles such as "Chương 1" appear on English pages. The backend never receives the visitor's locale.

## Goals

- `/en` pages show English course content and `/vi` pages show Vietnamese.
- Translatable fields: course title, short description, long description; chapter title; lesson title and lesson description.
- If a field has no text in the requested language, show the other language. A page never shows an empty title.
- Admins enter content per language and must give a title in at least one language.
- The five live courses get reviewed English and Vietnamese text.

## Non-goals

- More than two languages.
- Translating the slug: one slug per course, shared by both languages.
- Machine translation inside the app.
- Storing translated level or category: these are fixed values, translated through the UI message files.

## Decisions

| Question | Decision |
|---|---|
| Scope | Course, chapter and lesson text |
| Missing translation | Fall back to the other language |
| Existing content | Translations written by Claude, reviewed by the user, applied by script |
| Storage | One column per language (`titleEn`, `titleVi`, ...) |

Alternatives that were rejected:
- Translation tables: they would let new languages be added as rows, but every query would need a join for two fixed languages.
- One JSONB column per field: the long description is already a TipTap JSON string, so it would become JSON inside JSON, and it is harder to validate.

## Data model

New columns, all nullable text:

| Table | Columns |
|---|---|
| `Course` | `titleEn`, `titleVi`, `smallDescriptionEn`, `smallDescriptionVi`, `descriptionEn`, `descriptionVi` |
| `Chapter` | `titleEn`, `titleVi` |
| `Lesson` | `titleEn`, `titleVi`, `descriptionEn`, `descriptionVi` |

Descriptions stay TipTap JSON strings. Each table gets a CHECK constraint that `coalesce(titleEn, titleVi)` is not null.

Migration `0006_bilingual_content.sql`:

1. Add the new columns.
2. Copy each old value into the `Vi` column when it contains Vietnamese letters (a regex over Vietnamese-specific characters such as ă, â, đ, ê, ô, ơ, ư and the tone-marked vowels), otherwise into the `En` column. The match is done per field, so a course with an English title and a Vietnamese short description is split correctly.
3. Drop the old `title`, `smallDescription`, `description` columns from those tables.
4. Add the CHECK constraints.

After the migration, every existing page still shows its current text. The translation script then fills the missing language.

`schema.ts` and the Drizzle snapshot are updated to match. Generate the migration with `drizzle-kit generate`, then hand-edit it for the data copy step.

## Locale resolution (backend)

A single pure module, `backend/src/lib/localize.ts`:

- `type Locale = "en" | "vi"`, and `parseLocale(value)` returns `"en"` for anything unknown.
- `pickText(row, field, locale)` returns `row[field + Locale] ?? row[field + OtherLocale] ?? null`.
- `localizeCourse`, `localizeChapter` and `localizeLesson` map a database row to the existing public shape (`title`, `smallDescription`, `description`) and drop the per-language columns.

These public read endpoints accept an optional `locale` query parameter (default `en`) and return the same response shape as today:

- `GET /api/v1/courses`
- `GET /api/v1/courses/by-slug/:slug`
- `GET /api/v1/courses/by-slug/:slug/sidebar`
- `GET /api/v1/courses/lessons/:lessonId`
- `GET /api/v1/courses/enrolled`

Admin endpoints work on both languages:

- `GET /admin/courses`, `/admin/courses/recent` and `/admin/courses/:id` return the `En` and `Vi` columns. The list and recent endpoints also return a resolved `title` for cards.
- The POST and PUT `/admin/courses` body (`courseCreateBodySchema`) replaces `title`, `smallDescription` and `description` with the six per-language fields. Validation requires `titleEn` or `titleVi`.
- The chapter and lesson create/update bodies replace `name` with `nameEn` and `nameVi`. The lesson body replaces `description` with `descriptionEn` and `descriptionVi`.
- `courseSummarySchema` is updated to match.

The enroll endpoint takes an optional `locale`. The Stripe Checkout product name uses the course title in that language.

## Frontend

- `api.ts` and `server-api-client.ts` add `locale` to the public course read calls. Client code reads it from `useLocale()`. Server components read it from `getLocale()`.
- Every query key in `query-keys.ts` that holds course content gets the locale as an extra segment, so React Query never shows English data on `/vi`.
- Display components keep reading `title`, `smallDescription` and `description`. Response types do not change.
- The Level and Category badges are translated through the `courses` message namespace in `messages/en.json` and `messages/vi.json`.
- Admin forms (create course, edit course, new chapter, new lesson, lesson form):
  - A small `LocaleTabs` component shows an EN | VI switch above each group of translatable fields, and both languages stay in form state.
  - The zod schemas in `zodSchemas.ts` get per-language fields with a refinement: at least one title is required.
  - The slug is generated from `titleEn` when it is set, otherwise from `titleVi`.
  - The rich text editor is reused once per language.
  - Admin cards and the course structure tree show the title in the admin's current UI language, falling back to the other.

## Seed data and import

- Each `sample-courses/*/manifest.json` changes `title`, `smallDescription`, chapter `title` and lesson `title` into `{ "en": ..., "vi": ... }` objects. Markdown descriptions get optional `.vi.md` files beside the English ones.
- `import-courses.ts` writes the new columns, and its hard-coded `CHAPTERS_MAPPING` becomes bilingual. Its unit test is updated.

## Translating the live courses

- `backend/scripts/course-translations.json` holds reviewed text for the five live courses. Keys are the course slug, the chapter position and the lesson position, so ids are not needed.
- `backend/scripts/apply-course-translations.ts`:
  - It runs against `DATABASE_URL`.
  - With `--dry-run` it prints every field it would set and changes nothing.
  - Without it, it writes inside one transaction and only fills empty columns, unless `--overwrite` is passed.
  - It fails if a slug or position in the JSON does not exist.
- Order: run it on the local Docker copy first and check `/en` and `/vi` there. Then the user runs it on Neon.

## Testing

- Unit tests for `localize.ts`: language picked; fallback both ways; null when both are empty; unknown locale treated as `en`.
- Service and controller tests check that public reads respect `locale`, and that admin reads and writes carry both languages.
- Update the fixtures that use `title`, `name` or `description` (`tests/support/lmsRows.ts`, `e2e-fixtures.ts`) and the integration tests `course-access` and `course-ordering`.
- Migration test on a scratch Postgres: run 0000 to 0006 on a copy of the current data, then check that the Vietnamese and English values land in the right columns.
- Frontend:
  - Query-key tests include the locale.
  - `server-api-client` tests send the locale.
  - The admin form tests cover the EN | VI tabs, the at-least-one-title rule and the slug source.
  - Update `public-course-seo-boundary.test.ts` and the e2e learning test.
- Bruno: update the request bodies in `05-admin-courses` to the per-language fields. Add a public-detail request with `?locale=vi`, and assert that it returns the Vietnamese title and falls back when the Vietnamese title is empty.
- Manual check: run locally against the Docker copy and view home, course list, course detail, dashboard, lesson player and admin edit in both `/en` and `/vi`.

## Rollout

Backend and frontend are both on Vercel.

1. Merge to main only after all checks pass locally.
2. Apply migration 0006 to Neon. The user runs this command; Claude Code blocks Claude from writing to production.
3. Deploy backend and frontend together, because the admin API shape changes. The old frontend cannot edit courses once the new backend is live.
4. Run `apply-course-translations.ts` on Neon: dry run first, then for real.
5. Check `/en` and `/vi` on the live site.

Rollback: migration 0006 cannot be reversed without data loss. Take a `pg_dump` of Neon before step 2.

## Out of scope

- Moving Bruno tests off the production database. The local `backend/.env` points at Neon. This is a separate fix and should be done before running Bruno again.
- Course search by translated text: the site has no search today.
