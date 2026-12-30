---
name: new-api-use-case
description: Use when adding or changing an operation of the ViLearnest API in apps/backend - a new endpoint, use case, port, repository method or SQL query - or when the web needs data that the API does not give yet.
---

# New API use case

One operation passes through all four crates. Copy the shape of an operation that exists:
"finish a lesson". Its parts, under `apps/backend/crates/`:

| Part | Example | Its test |
|---|---|---|
| Rule and port | `domain/src/learning/ports.rs` | beside the code |
| Use case | `application/src/learning/complete_lesson.rs`, named in `mod.rs` | `application/tests/all/learning.rs` |
| Fake of the port | `application/tests/all/fakes/courses.rs` | |
| SQL | `infra/src/postgres/learning_repository.rs` | `infra/tests/all/courses.rs` |
| Wiring | `http/src/container.rs` | |
| Route | `http/src/routes/lessons.rs` | `http/tests/workflows/courses.rs` |
| Requests of the running API | `bruno/06-learning-access/`, `bruno/coverage/inventory.json` | |

## Order

1. Write the test of the use case and see it fail. Then port, fake, use case.
2. Write the test of the repository. The new port method must exist before it compiles: return a
   wrong value, see the test fail, then write the SQL and run `npm run sqlx`, which has its own
   database. Rows need their parents: a test creates the user and the course first. One test alone:
   `cargo nextest run --profile integration <name>`, with `DATABASE_URL` of the test database.
3. Write the workflow test and see it fail. Then route and wiring. Two methods on one path share one
   `routes!(…)`. A new error code goes into `CODES` in `http/src/problem.rs`.
4. `npm run openapi`, then `npm run openapi:types`. Commit what they write.
5. Add the Bruno requests: the success, reading back the result, one for each refusal, and one without
   a session (`80-AUTH-anonymous-…`). List each in `inventory.json` below the
   route that it calls; `npm run test:bruno:tooling`
   says what is missing.
6. `npm run verify`, `npm run test:backend:db`, then the Bruno suite of the folder
   (`bruno/README.md` says how to start the API and the helper; `PORT` and `BRUNO_HELPER_PORT`
   change their ports).

`npm run test:api:coverage` rewrites `docs/testing/bruno-business-coverage.md` and marks whatever has
no evidence as `not-run`. Run it only after `test:api:core` and `test:api:storage`, with
`-- --evidence .bruno-reports/evidence.json`.

## Questions to settle first

- Who may do it? The use case asks the `Actor`, never the route.
- What happens the second time? Commands like "finish" succeed again.
- What must succeed together? That is one repository method with one transaction.
