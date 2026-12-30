# From the old API tests to the Rust tests

Every test file of `backend/tests`, and what covers the same behaviour in `apps/backend/crates`.
Names are test functions. This file goes away together with `backend/`.

| Old file | Now covered by |
|---|---|
| `unit/app` | `http/tests/all/problem.rs`: `each_kind_has_its_status` |
| `unit/apply-course-translations` | `application/tests/all/imports.rs`, `infra/tests/all/imports.rs`: `translations_leave_newer_edits_alone` |
| `unit/arcjet` | Arcjet is gone. The rate limit is in `http/tests/workflows/rate_limit.rs` |
| `unit/auth-cookie-config` | `http/tests/workflows/accounts.rs`: `the_cookie_is_locked_down_and_new_at_every_sign_in`. The setting `AUTH_COOKIE_SECURE` is gone |
| `unit/auth-schema` | `infra/tests/all/accounts.rs`: `a_new_user_is_stored_like_better_auth_did` |
| `unit/auth` | `application/tests/all/accounts.rs`, `http/tests/workflows/social.rs` |
| `unit/course-service`, languages | `domain/src/locale.rs`, `http/tests/workflows/courses.rs` |
| `unit/course-service`, editing | `application/tests/all/courses.rs`, `infra/tests/all/courses.rs`: `a_lesson_keeps_what_a_change_leaves_out` |
| `unit/course-service`, payments | `application/tests/all/enrollments.rs`, `infra/tests/all/stripe.rs`: `a_checkout_sells_a_known_price_or_a_named_amount` |
| `unit/email` | `infra/tests/all/smtp.rs`. Without a real key, development logs the mail |
| `unit/enrollment-migration` | `infra/tests/all/migrator.rs`: `both_ways_lead_to_the_same_schema` compares defaults and triggers |
| `unit/import-courses` | `domain/src/imports/text.rs`, `infra/tests/all/imports.rs`: `prepared_folders_are_read` |
| `unit/integration-database`, `integration/database-harness` | Not needed: `#[sqlx::test]` gives each test a new database |
| `unit/lms-rows`, `integration/product-fixtures`, `integration/e2e-fixtures` | Tests of test helpers. They move with the helpers to `packages/test-support` |
| `unit/localize` | `domain/src/locale.rs` |
| `unit/package-scripts` | Not needed: it checked an npm script of the old API |
| `unit/profile-schema` | `infra/tests/all/profiles.rs`: `a_profile_is_read_back_as_it_was_written` |
| `unit/profile-service` | `domain/src/profiles/profile.rs`, `http/tests/workflows/profiles.rs` |
| `unit/require-one-language` | `domain/src/courses/course.rs`: `a_course_needs_a_title_and_sensible_values` |
| `unit/storage-routes` | `http/tests/workflows/profiles.rs`: `files_are_uploaded_and_deleted_by_their_owner` |
| `unit/webhook-route` | `http/tests/workflows/enrollments.rs`: `stripe_reports_payments`, `infra/tests/all/stripe.rs` |
| `integration/admin-access` | `http/tests/workflows/admin_access.rs` |
| `integration/auth-compatibility` | Passwords: `infra/src/security/scrypt_hasher.rs`: `accepts_a_password_that_better_auth_stored`. Old sessions end on purpose: everybody signs in once |
| `integration/bilingual-migration`, `integration/legacy-text-drop-migration` | Not needed: these migrations ran long ago and are part of `0001_baseline.sql` |
| `integration/checkout-confirmation` | `http/tests/workflows/enrollments.rs`, `application/tests/all/enrollments.rs`: `a_checkout_must_be_paid_and_belong_to_the_learner` |
| `integration/course-access` | `application/tests/all/learning.rs`, `http/tests/workflows/courses.rs` |
| `integration/course-deletion` | `infra/tests/all/courses.rs`: `deleting_takes_what_is_inside_and_leaves_the_neighbours` |
| `integration/course-ordering` | `infra/tests/all/courses.rs`: `siblings_swap_places`, `a_refused_order_changes_nothing`, `a_failure_in_the_middle_undoes_the_whole_order` |
| `integration/payment-activation` | `infra/tests/all/enrollments.rs`. One rule changed: another amount than the price of today is accepted, because the price at checkout is honoured |
