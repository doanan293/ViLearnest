# Test boundaries and browser verification

## Scope

Phase 1 implements Jest + Playwright Test + Bruno with four root code/document directories. Backend integration no longer imports Bruno. Shared fixture rows and isolated DB harness belong to backend test support; Bruno keeps run manifests and provider recovery.

## Evidence

Verification uses a dedicated PostgreSQL 17 container/database named `lms_boundaries_test`, migrated using the existing migrations. Chromium is the only browser checked. No development database or live provider charge is used.

| Check | Result |
| --- | --- |
| Jest BE unit | 16 suites, 39 tests passed |
| Jest FE | 58 suites, 143 tests passed in isolated checkout |
| Jest Bruno tooling | 15 suites, 63 tests passed |
| BE integration before E2E CLI addition | 7 suites, 16 tests passed |
| E2E fixture CLI integration | 2 tests passed, invalid UUID/missing DB rejected |
| Bruno integration | 3 suites, 16 tests passed with a fresh run store |
| Playwright Chromium | 3 tests passed twice, each run with fresh UUID scopes |
| BE / Bruno test typecheck | Passed |
| BE build and Bruno build | Passed |
| Next.js production build | Passed as part of both successful Playwright runs |
| Product and Bruno Biome checks / import boundaries | Passed; zero import violations |

The complete combined integration runs, Bruno live request counts and final review are recorded below after their commands finish. Table entries above describe observed checks, not inferred provider/Desktop parity.

## Changes exposed by browser tests

Login intentionally navigates to the localized public home; the browser test follows that behavior, then opens the dashboard and verifies the session after reload. The first browser run exposed protected server queries swallowing Next.js `notFound()` and rendering fabricated content. The narrow fix propagates 401/403/404 to not-found and network/server errors to the existing error boundary. Protected SSR uses `fetchQuery`, so authorization errors cannot be swallowed by prefetch. Four Jest regressions failed before the fix and passed afterward; browser refusal now positively checks the 404 page.

## Baseline and limitations

The user's main checkout already has `docs/performance/ux-performance-audit.md` deleted. Its existing FE documentation test fails in that state. The isolated branch retains the committed document and passes that test; integrating this branch does not restore the user's deleted file. Neither that test nor the deleted documents were changed.

Live Stripe/S3 suites, card payment, provider webhook delivery, OAuth and Bruno Desktop have not been verified by these browser tests. The scope excludes migration changes and API contract redesign; those remain later phases. E2E uses a local test-only auth secret, dry-run Arcjet configuration and no external email/provider operation.
