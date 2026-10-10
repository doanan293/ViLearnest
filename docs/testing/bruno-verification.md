# Bruno verification record

This document records observed verification results. Coverage inventory and
per-suite results will be added as the collection redesign is implemented.

## Baseline before implementation

Observed on 2026-10-10 with dependencies installed from `package-lock.json`:

| Command | Result |
| --- | --- |
| `npm ci` | Completed; npm reported 69 dependency advisories (37 moderate, 30 high, 2 critical). |
| `npm run test` | Backend: 24 of 25 suites and 77 of 78 tests passed; `backend/tests/bruno-route-coverage.test.ts` fails because `docs/testing/bruno-api-coverage.md` is already deleted in the working tree. Frontend: 56 of 57 suites and 138 of 139 tests passed; `frontend/tests/app/performance-audit-doc.test.ts` fails because `docs/performance/ux-performance-audit.md` is already deleted in the working tree. |
| `npm run build` | Passed. |
| `npm run check` | Passed for backend and frontend. |
| `npx bru --version` | Bruno CLI 3.5.0. |
| PostgreSQL before setup | No local server was listening on the default port; `TEST_DATABASE_URL` was unset. |

An isolated, temporary PostgreSQL 16 container is used for integration checks at
`127.0.0.1:55432`, database `andv_lms_bruno_test`. Its volume is ephemeral and
is removed when the container is stopped. No development database is used.

The user's pre-existing deletion of `docs/testing/bruno-api-coverage.md` is also
preserved. No baseline collection execution was attempted because no application
database/provider credentials were validated at this stage.

## Integration harness

The backend integration Jest configuration requires an explicit
`TEST_DATABASE_URL` and accepts only a PostgreSQL database name that clearly
contains a `test` component. Its setup assigns that URL to `DATABASE_URL` before
application modules load. The harness owns and closes its PostgreSQL client.

Verified during Task 1:

- Unit tests reject a missing test URL and a database name without a `test`
  component (2 passed).
- Integration tests connect to the configured database and preserve an
  unrelated sentinel row when deleting a test-owned row (2 passed).
- Starting the integration runner without `TEST_DATABASE_URL` fails with the
  explicit configuration error.
- Backend Biome check passed; backend TypeScript build passed.
