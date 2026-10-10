# Bruno business coverage redesign

Date: 2026-10-10
Status: Written specification awaiting user review

## Intent and agreed scope

The user wants the entire Bruno collection optimized for meaningful API and
business coverage, removing low-value checks and filling important gaps. They
selected equal support for Bruno Desktop and CLI, including a one-click full
Desktop run and independently runnable business folders. They also approved
fixing backend defects reproduced by the new tests, with regression coverage.

The in-chat design was approved before this document was written. Approval of
this written specification is the next gate; implementation has not begun.

Success means tests detect incorrect business outcomes, identify the failing
scenario clearly, and run repeatedly without depending on previous folders.
Request count is not a target. Route coverage and business coverage are reported
separately, with explicit exclusions and execution evidence.

## Current evidence

- The collection has 142 HTTP requests across 13 folders, including 31 requests
  named for unauthorized access.
- `bruno/collection.bru` injects one shared `authToken` into requests whenever it
  is present. Anonymous and provider requests therefore need explicit isolation.
- Node runners maintain request lists separately from the Desktop folder order.
- User/admin workflows require storage configuration even for unrelated checks.
- Reorder tests submit one item at position 1 and assert success without proving
  a persisted change in order.
- Logout clears the client token before the subsequent unauthorized check;
  this does not establish server-side invalidation of the original credential.
- Some Jest tests check filenames, source substrings and README headings.
  The existing route audit checks a Markdown inventory rather than executable
  request coverage and uses a hardcoded list of route source files.
- Seed deletes courses by the broad `bruno-%` slug pattern and recreates shared
  users, which makes unrelated workflows interfere.
- Reading the completion controller, service and repository shows a progress
  write without an enrollment check. Public course lookup filters by slug only.
  Enrollment activation filters by enrollment ID and overwrites its user ID.
  These are investigation targets; reproduce behavior before claiming a fix.

The working tree already contains deletions of
`docs/testing/bruno-api-coverage.md` and
`docs/performance/ux-performance-audit.md`. Preserve those user changes. Replace
the old coverage dependency with the new inventory rather than restoring a
deleted document. Report unrelated baseline failures separately.

## Architecture and execution

Use one Bruno collection with these ordered business folders:

1. `01-system`: health, OpenAPI availability and representative public contract.
2. `02-auth`: account registration, verification, login, reset and logout.
3. `03-profile`: learner profile and administrator user management.
4. `04-public-courses`: publication visibility and public response boundaries.
5. `05-admin-courses`: course/chapter/lesson CRUD, ordering and dashboard effects.
6. `06-learning-access`: enrollment boundaries and learner-specific progress.
7. `07-payment`: checkout initiation and signed webhook business transitions.
8. `08-storage`: presign, upload, object verification and deletion.

Each stateful folder owns setup, logins, scenarios and cleanup. Running a folder
means running that folder from its first request; arbitrary requests may require
the folder's setup. No folder reads IDs, credentials or storage objects created
by another folder. Read-only system checks do not need seeded data.

Desktop and CLI execute the same ordered `.bru` requests and assertions. CLI
selects folders; it does not reproduce scenario order in a second request list.
Reuse the existing gated helper API for both entry points. This makes helper
enablement an explicit requirement for CLI stateful suites as well as Desktop.
Helpers prepare fixtures, read test-only OTPs, sign synthetic events and clean
up; business actions being tested still go through the actual application APIs.

Keep `test:api` and `test:api:all` as full runs. Provide `test:api:core` for folders
01–06 and named commands for individual folders. Keep existing payment and smoke
entry points; document replacements for the old workflows/edge grouping.
Smoke is a small read-only selection from the same requests, with explicit
anonymous context. Command selection may list folders or smoke requests, but
must not duplicate a stateful scenario's internal ordering.

Full runs require database, helper configuration, usable email delivery/test
transport, Stripe test configuration and S3-compatible storage. Core execution
does not require working Stripe or storage credentials. Payment/storage folders
fail at a named preflight if their dependencies are unavailable. An intentionally
excluded integration is reported as not run, never as passed.

Target the repository's pinned Bruno CLI 3.5.0 first. Use only script APIs
verified against that version; record the Desktop version used for validation.
Do not require an upgrade merely to restructure the suite.

## Fixture ownership and authentication

Use a unique run ID and a known suite name to namespace fixture users, courses,
slugs and external resources. Setup returns the fixture IDs; requests must not
depend on fixed global IDs or query whichever record happens to be first.
Create an administrator and two learners where actor isolation matters, with
explicit Active/Pending/no-enrollment fixtures and Draft/Published/Archived
courses as needed. Database setup is transactional.

Track exact resources owned by each run, including API-created resources.
A small ignored local manifest can retain provider IDs/object keys needed for
recovery. Validate run/suite identifiers and resource ownership in helpers;
cleanup must not accept arbitrary database IDs or object keys for deletion.
Never use a broad slug prefix to delete potentially unrelated courses.

Normal runs execute cleanup after scenarios. CLI additionally attempts cleanup
on failure while retaining the original failure exit code. Desktop must include
a visible cleanup request and documented recovery action for aborted runs;
do not promise cleanup after the application is forcibly closed. Recovery accepts
an explicit owned run ID and is repeatable. Failed cleanup reports remaining
resource identifiers without credentials.

Keep named session variables for admin, learner A and learner B. Every request
selects an actor or anonymous context explicitly. Clear or disable cookie-jar
state so it cannot silently substitute for the chosen actor. Do not forward LMS
credentials to presigned object-storage URLs. Logout tests retain and replay
the original credential against a protected endpoint after signing out.

Helpers remain explicitly enabled and token-protected, are unavailable in
production, and operate only on test-owned accounts/resources. OTP extraction
and event signing must not become general-purpose credential or signing APIs.

## Scenario and assertion requirements

| Area | Required business evidence |
| --- | --- |
| System | Health response and usable OpenAPI document; independent of fixture creation. |
| Auth | Sign up an isolated account; verify email; successful login and wrong-password rejection; password reset with invalid OTP rejection and used-OTP rejection; old password fails and new password works; signed-out credential fails on replay. |
| Profile | Read/write/read-back of meaningful fields and normalization; invalid update preserves prior data; learner A's changes do not affect B; learner cannot use administrator profile endpoints; admin can read/update the intended user; missing user is handled. |
| Public courses | Published course appears in list and detail; Draft and Archived courses are absent from public list/detail; publication transitions affect visibility; public payload excludes protected lesson content/media; missing slug is handled. |
| Admin courses | CRUD values persist; create two chapters and two lessons, change ordering and read exact IDs/positions back; invalid/missing-parent operations do not partially mutate data; delete lesson/chapter/course and verify relevant descendants are inaccessible; dashboard counts change by fixture deltas rather than assuming an empty database. |
| Learning | Active enrollment permits access; no enrollment and Pending deny sidebar, protected lesson content and completion; A and B have isolated enrollment/progress; completion persists; repeated completion does not duplicate progress; missing lesson is handled. |
| Payment | Checkout creates Pending state without access; unpaid signed event does not activate; paid valid event activates only the matching enrollment; repeated event preserves a single enrollment and stable amounts/counts; malformed signature, invalid metadata and mismatched owner/course/enrollment never grant access; already-active enrollment stays active on repeat enroll. |
| Storage | Anonymous requests denied; malformed input rejected; authenticated presign returns usable URL/key; upload fixture bytes and verify stored bytes/content type, then delete and verify absence using authenticated provider access; cleanup can repeat. |

The publication policy above applies to public discovery/detail. Existing Active
learners retain protected access to archived courses; archival is not a new
revocation feature. Missing public/unpublished detail returns 404. Valid
authenticated attempts to read or complete lessons without Active enrollment
return 403, and nonexistent lessons return 404. Update response schemas with
backend fixes where required.

Storage currently permits authenticated learners to upload, which supports
profile avatars. Preserve that capability; do not make uploads admin-only.
Object ownership restrictions would require an explicit application policy and
possibly metadata/migration work. Record that gap separately rather than
inventing a new ownership model under collection maintenance.

Reorder negative coverage includes duplicate IDs/positions, invalid positions,
missing IDs and mixed parents. Require a single parent per reorder batch and
positive integer positions. On rejection, previously stored order is unchanged;
successful multi-row changes are atomic. Do not introduce unrelated reorder UI
or a new public request shape.

Retain protection checks for every protected first-party endpoint, using valid
payloads so input validation cannot mask authorization. Include learner-versus-
admin denial on administrator endpoints. Group by business folder and share
small assertion utilities only where they improve clarity. Retain representative
missing-field, invalid-type and meaningful boundary cases; exhaustive validation
combinations belong in backend tests.

Assertions verify exact expected status, stable response fields and observable
effects. For rejected writes, read back the affected state. Avoid permissive
status lists such as `[400, 404]` unless a documented external contract requires
them. Do not assert arbitrary latency thresholds, random IDs or dynamic text.

## Payment coverage boundaries

Bruno exercises real test-mode checkout creation and the real HTTP webhook
handler with synthetic signed events. The report labels this accurately: it
does not prove that Stripe actually charged a card or delivered an event.
Sign events server-side without exposing the webhook secret to Bruno reports.

Backend integration tests exercise paid checkout confirmation, unpaid sessions,
ownership mismatches, invalid metadata and replay using a controlled Stripe
client and a real test database for persistence-sensitive behavior. Existing
unit tests alone do not establish transaction or database constraint behavior.
Synthetic signed webhook scenarios may use run-scoped pending fixtures without
creating a separate remote Stripe session for every negative case.

Activation validates existing enrollment ownership and course association before
updating it; it must never transfer an enrollment to another user. Amounts use
an explicitly documented unit conversion between Stripe minor units and the
application's stored amount. Replays cannot inflate enrollment or dashboard
counts. Confirm the existing pricing model in the regression tests before
changing amount comparisons; this work does not add discounts or currencies.

Do not add new payment methods, refunds, subscriptions or provider features.
Unpaid completed events must not unlock content. Document delayed-payment support
as outside this collection redesign if the application does not implement it.

## Coverage accounting and test maintenance

Create a machine-readable inventory under `bruno/coverage/` with normalized
method/path, access policy, business scenario IDs, `.bru` references and backend
test references. Generate a readable report from that inventory and execution
results rather than treating manually written Markdown as coverage evidence.

Compare inventory with registered application routes collected during Fastify
registration, including explicit adapter routes. Validate Bruno files with the
available parser and compare their method/URL with the inventory, normalizing
path parameters and trailing slashes. New undocumented product routes and
missing/stale request references fail the coverage check.

Better Auth's wildcard is not a claim to test every plugin endpoint. Enumerate
the concrete auth operations used by this application and mark OAuth browser
redirect/account-linking flows as outside automated Bruno coverage. Document
generated docs routes and internal fixture helpers separately from product APIs.
Internal helper authorization/scope behavior still receives backend tests.

Distinguish inventory completeness, implemented assertions and last execution
status. A route with only a 401 check is protected-route coverage, not successful
business coverage. Static inspection cannot establish that a scenario passed.

Remove or replace Jest tests whose only purpose is enforcing old paths, exact
script text or documentation headings. Keep meaningful helper tests for fixture
ownership, signatures, configuration and isolation. Do not broadly remove
unrelated frontend/backend tests.

## Backend fixes and change boundaries

For each suspected defect, first add a failing behavioral regression, confirm
the intended rule in this spec, then apply the smallest service/repository/route
fix and rerun the regression. Add HTTP-level coverage where authorization or
serialization matters and database integration coverage where persistence does.
Fixes can change incorrect status codes or exposed response fields; inspect
frontend consumers and verify compatibility before removing fields.

Unsettled product rules are recorded for a focused decision instead of being
encoded as guessed assertions. Keep the work centered on existing APIs and
their fixtures; no frontend redesign, new CI platform, OAuth automation, load
testing framework or generic testing DSL is included.

## Verification and acceptance

1. Record existing backend test/build/check failures before implementation.
2. Validate the inventory against registered routes and parsed requests.
3. Run focused behavioral tests for helpers and each backend fix, then required
   workspace test, build and check commands. Attribute pre-existing failures.
4. Run each business folder independently from a clean session.
5. Run the complete CLI suite twice; verify repeatability and fixture cleanup.
6. Exercise an assertion failure and an interrupted run; verify failure reporting
   and recovery without deleting another run's data.
7. Validate one-click full Desktop execution and independent folder execution
   with the same collection/environment contract. If Desktop cannot be operated
   in the environment, report this as unverified and provide exact manual steps.
8. Report provider tests separately from core tests, with versions, commands,
   pass/fail/not-run status and any remaining coverage gaps.

Completion requires meaningful coverage for every first-party product route
under the declared policy, the business cases above implemented at their named
test layer, and no known reproduced in-scope defect left hidden by weakened
assertions. Environment-blocked checks remain explicitly unverified.

## Deliverables and planning handoff

- Reorganized Bruno requests, environment contract and shared test utilities.
- Run-scoped setup/cleanup helpers and simplified CLI folder runners.
- Route/scenario inventory and generated coverage report.
- Backend fixes with behavioral regressions for reproduced defects.
- Updated command documentation and Desktop/CLI/recovery runbooks.
- Verification report with provider and manual Desktop limitations, if any.

After the user approves this written specification, use the writing-plans skill
to produce a concrete implementation plan. The user then reviews that plan
and selects its execution method before implementation starts.

## Architecture correction — 2026-10-10

The user requires Bruno tooling outside the backend. All fixture/helper/provider/coverage code and tooling tests live in `bruno/tooling` and `bruno/tests`. A separate loopback helper server uses `helperUrl`; the LMS backend has no Bruno routes, settings or imports. Product regression integration tests live in `tests/integration` and use a generic database harness in `tests/helpers`. This supersedes the earlier backend helper placement.
