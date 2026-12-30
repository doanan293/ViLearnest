# Refactor baseline

Recorded on 2026-12-30 at commit `e708430`, before the monorepo refactor. Node 24.15.0, clean `npm ci`, PostgreSQL 17 in Docker, one isolated database per suite.

| Suite | Files | Tests | Result |
| --- | --- | --- | --- |
| `npm run check:all` | | | passed |
| Backend, web and Bruno typecheck | | | passed |
| `typecheck:tests` (backend) | | | failed: `tests/unit/auth.test.ts(43,52)` TS2339, `trustedProviders` |
| Backend unit | 19 | 71 | passed |
| Web unit | 63 | 167 | passed |
| Bruno tooling | 15 | 63 | passed |
| Backend integration | 10 | 28 | passed |
| Bruno integration | 3 | 16 | 15 passed, 1 failed |
| E2E | 2 | 4 | passed |
| Bruno `core` | 6 suites | 161 requests | passed |

The Bruno integration failure is in `bruno-fixtures.test.ts`, "cleans one run without touching another run": its unrelated course row has no title, which the `Course_title_required` constraint has rejected since the bilingual migrations.

Payment and storage suites were not run. They need Stripe and S3 test keys.
