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

## Storage verification

Task 8 ran `bru run 08-storage --env local --disable-cookies --bail` against the
configured S3-compatible provider: 25/25 requests passed. The run uploaded a
text file, PNG and MP4 through presigned URLs, registered each exact key before
upload, confirmed content type, byte count and SHA-256 through authenticated
provider reads, deleted each object through the API, and confirmed provider
absence. Run cleanup completed with no remaining objects. Probe tests also
confirmed that only provider NotFound results mean absence; permission and
network errors remain failures. A simulated provider outage left the key in a
recoverable `cleaning` manifest, and a subsequent cleanup removed it.

The storage upload and delete endpoints remain authenticated by LMS session but
do not enforce per-user object ownership. This remains a separate application
policy gap; the new run-scoped Bruno helper only constrains test-fixture keys
and cleanup.

## Payment verification

Task 9 ran `bru run 07-payment --env local --disable-cookies --bail` against a
real Stripe test account: 32/32 requests passed. Bruno created a real test
customer and Checkout Session, then submitted synthetic webhook payloads with
valid Stripe signatures through the application's real signature verification.
It did not submit a card payment. The paid event activated the owned enrollment;
unpaid and malformed signed variants left access unchanged. Both learners'
access/list results and the one-time dashboard enrollment increment were read
back through the API.

Cleanup expired the open test Checkout Session and deleted the run-owned Stripe
customer. Stripe retains the expired session as provider history, so cleanup
reports its ID in `retained` and reports retryable cleanup failures separately
in `remaining`. Regression integration tests verified ownership checks,
amount conversion (`49` pending dollars to `4900` active cents), and concurrent
webhook replay without duplicate activation.

## Tooling separation requested by the user

Bruno support code and unit tests were moved out of `backend/`. The helper now runs as a separate loopback server; the product no longer registers helper routes or reads helper configuration. Storage uses the normal `uploads/<timestamp>-<filename>` key convention; the external test helper validates the run UUID embedded in each filename.

After relocation, backend and tooling builds passed, all 23 integration tests passed, and the auth and real-provider storage suites passed 22/22 and 25/25 requests against separate product/helper processes. The helper-boundary regression asserts that the product API returns 404 even with helper flags set.

## Executable coverage inventory

Task 10 validated 73 actual Fastify route registrations and 47 product/delegated operations against parsed requests and maintained scenario references. Coverage regression tests passed 12/12 across inventory/registration/auth helper suites. The generated report defaults to `not-run` unless execution evidence is explicitly supplied. Helper requests do not count as product coverage.

Added frontend-used email-existence, Better Auth client-session and email-OTP login cases passed in the independent auth suite (32/32). Active lesson content and enrollment membership checks were added to learning-access, which passed 20/20 requests after correcting the list DTO field name (`Course`).
