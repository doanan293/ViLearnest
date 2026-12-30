# Bruno business API tests

The collection has eight independently runnable folders: system, auth, profile, public courses, admin courses, learning access, payment and storage. Each stateful folder creates its own run-owned accounts/resources, reads back business results and cleans them up.

## Code boundaries

- `bruno/tooling`: standalone helper, fixtures, provider probes, CLI runner and coverage validator.
- `bruno/tests`: tooling unit and fixture integration tests.
- `packages/test-support`: the sample rows and the connection to the test database.
- `apps/backend/`: the API. It has no Bruno routes or settings, and Bruno reads nothing from it but `openapi.json`.

## Local prerequisites

Install with `npm ci` and start the database with `npm run dev:stack`. The API and the helper use the same isolated PostgreSQL database, whose name must contain `test`; the helper refuses any other name and reads no `.env` file.

```sh
export TEST_DATABASE_URL=postgres://postgres:local@localhost:5432/vilearnest_test
DATABASE_URL="$TEST_DATABASE_URL" npm run migrate
(cd apps/backend && APP_ENV=development DATABASE_URL="$TEST_DATABASE_URL" cargo run --bin backend-http)
```

Then, in another terminal:

```sh
BRUNO_DESKTOP_HELPERS_ENABLED=true BRUNO_DESKTOP_HELPER_TOKEN=bruno-desktop-local-token npm run bruno:helper
```

The helper binds only `127.0.0.1:5001`, requires explicit activation and a helper token, and refuses production activation. The API runs on port 5000. Use one helper process per run store.

The API stores only hashes of emailed codes, so the helper finds a code by trying all of them. Sign-ins are limited per visitor; the collection therefore signs a new visitor address for each, with `proxySharedSecret` from the environment, which must equal the API's `PROXY_SHARED_SECRET`.

Core suites need the backend, database and helper. They do not preflight or contact S3/Stripe. Payment needs a real Stripe **test** secret key and webhook secret. Storage uses the local one of `npm run dev:stack`. The API knows it; give the helper the same values:

```sh
export AWS_ACCESS_KEY_ID=mock-access-key AWS_SECRET_ACCESS_KEY=mock-secret-key AWS_REGION=us-east-1
export AWS_ENDPOINT_URL_S3=http://127.0.0.1:9000 AWS_BUCKET_NAME=mock-bucket
```

Run one CLI command at a time: the admin suite compares totals of the whole database.

## CLI commands

```sh
npm run test:api:smoke
npm run test:api:core
npm run test:api:auth
npm run test:api:profile
npm run test:api:public-courses
npm run test:api:admin-courses
npm run test:api:learning-access
npm run test:api:payment
npm run test:api:storage
npm run test:api
npm run test:api:all
npm run test:api:coverage
```

Smoke is read-only: system/public checks plus an anonymous protected request. Core selects folders 01–06; all selects all eight. Legacy workflows/edge commands print a migration notice and run core. No command performs a global seed/reset. Each CLI folder gets a fresh UUID and its own Bruno process.

Options include `--env`, `--base-url`, `--helper-url` and `--report-dir`. The runner uses pinned CLI 4.4.0. A helper token supplied through `BRUNO_DESKTOP_HELPER_TOKEN` is passed in the process environment, never command arguments. Reports in ignored `.bruno-reports/` contain only filenames, outcomes, HTTP status and counts, plus owned RunRef/cleanup metadata. Headers, bodies, error values, OTPs and signed URLs are discarded.

## Native Desktop

Import `bruno/`, select `local`, and set `baseUrl` to `http://localhost:5000` and `helperUrl` to `http://127.0.0.1:5001`. Configure the helper token to match the standalone server. Run a complete folder from its setup request; folders never depend on another folder's credentials or fixtures. Run the collection for all eight folders in sequence. The same requests/assertions run in Desktop and CLI.

Requests declare their actor. Collection scripts clear native cookies and select only that actor's explicit session cookie. Setup clears runtime variables before each new folder. Helper tokens accompany only helper calls; LMS sessions do not accompany presigned uploads. Desktop execution is a separate manual verification step; CLI results do not establish Desktop runtime parity.

For manual verification, run auth, profile and learning-access separately twice; then run the full collection. Check actor identities, progress isolation, valid/invalid payment access and final cleanup. Record the Desktop version and results in `docs/testing/bruno-verification.md`.

## Interrupted runs and cleanup

CLI always attempts scoped cleanup after process errors, assertion failures and SIGINT. A cleanup failure preserves the original failing exit status and prints a recovery command. After a forced termination or helper outage, restart the helper and use the retained RunRef from output or `.bruno-runs/<uuid>.<suite>.json`:

```sh
npm run test:api:cleanup -- --run-id <uuid> --suite <suite>
```

Desktop can run the folder's final cleanup request while its `runId` remains available, or use that CLI recovery command. Cleanup deletes only registered resources for that run. S3 failures remain in `remaining` for retry. Stripe open sessions are expired and owned customers deleted; historical Checkout Session records stay in `retained`, independently of cleanup failures. Repeated cleanup is safe. Stopping the CLI cannot cancel an already dispatched backend operation: after interruption, wait for pending API operations to finish and run the recovery command again. Auth/payment recovery rechecks exact run-owned accounts and provider resources; storage recovery retains and deletes its exact owned key ledger even when the manifest was previously marked cleaned.

Payment executes real test checkout initiation and synthetic signed webhook validation through the real signature verifier. It does not submit a card payment. External OAuth/browser redirects remain explicitly excluded and unverified.

## Tooling and integration checks

```sh
npm run test:bruno:tooling
npm run test:bruno:integration
npm run test:api:coverage -- --evidence .bruno-reports/evidence.json
```

The coverage check compares the operations in `apps/backend/openapi.json` with the actual Bruno files. It requires explicit exclusions and detects stale references and wrong methods. Without supplied execution evidence, its generated report says `not-run`. Ordering, progress and concurrent payments are covered by the Rust tests, see `docs/testing/rust-test-map.md`.
