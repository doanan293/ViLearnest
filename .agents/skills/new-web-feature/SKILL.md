---
name: new-web-feature
description: Use when adding a feature, page section, form, query or mutation to the ViLearnest web app in apps/web, or when deciding where a component, hook or piece of browser state belongs.
---

# New web feature

A feature is a folder in `apps/web/src/features/`. Others see only what its `index.ts` exports, or
`server.ts` for what runs on the server. Make only the folders that you fill.

| Need | Copy |
|---|---|
| Small feature with a query and mutations | `features/enrollments` |
| Private data, loaded on the server and kept fresh in the browser | `features/learning/components/EnrolledCoursesSection.tsx` |
| Public content for everybody | `features/courses` |
| Form with checked fields | `features/course-admin/components/CourseForm.tsx` |
| Tests | `apps/web/tests/features/<feature>/`, with `tests/support/` |

`apps/web/src/lib/query-guidelines.md` says which data belongs to a server component, to TanStack
Query or to local state. Read it before choosing.

## Order

1. Does the API give the data? If not, use the skill `new-api-use-case` first. Types come from
   `@vilearnest/api-client`, never by hand.
2. Does another feature already load it? Export its query options from its `index.ts` and its loader
   from its `server.ts`. A second query for the same data gets out of date.
3. Write the test and see it fail: logic in `lib/`, then the component. A test that renders on the
   server starts with `/** @jest-environment node */`; one that needs the real texts uses
   `EnglishTexts` from `tests/support/`.
4. Put texts into `src/messages/en.json` and `vi.json`, in a group with the name of the feature.
5. Use it in `src/app/[locale]/…`, and give its place in `loading.tsx` a skeleton of the same size.
6. `npm run verify`.
7. Look at it: `npm run dev`, both languages, light and dark, phone and desktop width. Then
   `npm run test:e2e` when a journey in `tests/e2e/` changed.

## State that only this browser knows

The server cannot read `localStorage`, `Date.now()` or the address after `#`. Render a neutral first
state and read the value after the first paint, as `features/auth/components/VerifyRequestForm.tsx`
does. Reading it while rendering breaks hydration. `localStorage` can also be blocked and then throws:
go on with the default.
