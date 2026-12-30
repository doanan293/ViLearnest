# Release runbook

Moves production from the Fastify API to the Rust API, in two releases. The owner runs every step;
nothing here is automatic. Release 1 only adds to the database, so it can be undone. Release 2
removes old data and cannot be undone without a backup.

## Release 1

### 1. Settings

First turn off automatic deployments in both projects on Vercel, or a push to `main` releases before
the database is ready.

Set these in the two projects. `.env.example` describes each one. The names that are new, or whose
value may have to change:

| Name | API | Web | Value |
|---|---|---|---|
| `APP_ENV` | yes | | `production` |
| `PROXY_SHARED_SECRET` | yes | yes | The same random text in both: `openssl rand -hex 32` |
| `API_BASE_URL` | yes | | Address of the web app |
| `PUBLIC_API_URL` | | yes | Address of the web app |
| `INTERNAL_API_URL` | | yes | Address of the API |
| `NEXT_PUBLIC_STORAGE_URL` | | yes | `https://<bucket>.t3.storage.dev` |

Before changing `API_BASE_URL` or `PUBLIC_API_URL`, write down the old value: undoing the release needs
it. Google and GitHub must know `<API_BASE_URL>/api/auth/callback/google` and `/github` as callbacks.
Add the new address there and keep the old one.

The names that must be there already: `DATABASE_URL`, `FRONTEND_URL`, `AUTH_GITHUB_CLIENT_ID`,
`AUTH_GITHUB_CLIENT_SECRET`, `AUTH_GOOGLE_CLIENT_ID`, `AUTH_GOOGLE_CLIENT_SECRET`, `RESEND_API_KEY`,
`EMAIL_FROM`, `AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY`, `AWS_REGION`, `AWS_ENDPOINT_URL_S3`,
`AWS_BUCKET_NAME` (or its older name `NEXT_PUBLIC_S3_BUCKET_NAME_IMAGES`), `STRIPE_SECRET_KEY` and
`STRIPE_WEBHOOK_SECRET`. The API and the build of the web stop and name what is missing.

### 2. Rehearse on a copy

Make a branch of the database in Neon and use its **direct** address, not the pooled one:

```sh
export DATABASE_URL='<direct address of the copy>'
npm run migrate -- --check
npm run migrate -- --adopt
npm run migrate
```

Put this address into `.env`, together with `NEXT_PUBLIC_STORAGE_URL` of production and the
`AUTH_GOOGLE_*` or `AUTH_GITHUB_*` values of an app that knows the callback
`http://localhost:5000/api/auth/callback/<google or github>`. Leave out the storage keys and Stripe.
Start `npm run dev`, sign in with a password and with that provider, and open a lesson of an enrolled
course. Afterwards take the values out of `.env` again and close the terminal.

### 3. Look at production, read only

`npm run migrate -- --check` with the direct address must say that the database is ready. Then, in
the SQL editor of Neon:

```sql
SELECT status, count(*) FROM "Enrollment" GROUP BY status;

SELECT "providerId", "accountId", count(*) FROM account
GROUP BY "providerId", "accountId" HAVING count(*) > 1;
```

Stop if there are `Cancelled` enrollments or if the second query returns a row, and decide what
happens to them first. Then:

```sql
SELECT id, slug, price, "stripePriceId" FROM "Course" WHERE "stripePriceId" LIKE 'price\_%';
```

These courses are sold for the price stored at Stripe, not for the one in the column `price`. Make
sure that both are the same.

In the storage bucket, look for files of type `image/svg+xml` or `text/html` below `uploads/`. The old
API accepted them from everybody. Delete those that no course uses.

### 4. Hosting

| Project | Root directory | Build |
|---|---|---|
| API | `apps/backend` | The `Dockerfile` there, as a container |
| Web | `apps/web` | Next.js. It reads the published courses, so the new API must run before |

- Turn on the rate-limit rule of the firewall for `/api/v1/auth/*`, and bot protection
- In Stripe, add the event `checkout.session.async_payment_succeeded` to the webhook
- Deploy a preview of the API and open `/health`, then a preview of the web that points at it

### 5. Release

1. Back up: make a branch of the production database in Neon and note its name and the time
2. With the direct address of production: `npm run migrate -- --adopt`, then `npm run migrate`
3. Deploy the API and open `/health`
4. Deploy the web right after it. In between, the old web may show errors

### 6. Try it

- Sign in with a password, with an emailed code, with Google and with GitHub
- The list of courses, one course, and a lesson of an enrolled course
- Upload a profile picture
- Change a course as an admin and see the change on its public page
- Send a test event from the Stripe dashboard and see `200` there

Everybody has to sign in once more: sessions of the old API end.

### Undo

In Vercel, promote the previous deployments of the API and the web. Do not build them again: the
folders of the old commit have other names. Put back the old `API_BASE_URL` and `PUBLIC_API_URL`. The database stays as it is: the
migrations only added to it, and new passwords are stored in the old format. People sign in again.

## Release 2

Starts only when release 1 has run well for some days and the owner says so. It is Task 21 of
[the plan](superpowers/plans/2026-12-30-monorepo-clean-architecture.md), and is not written yet.

1. Migration `0003` fills `amountMinor` for every enrollment. Back up, migrate, deploy the API.
   A payment confirmed in that minute may fail once; Stripe sends it again
2. This must return 0: `SELECT count(*) FROM "Enrollment" WHERE "amountMinor" IS NULL;`
3. Migration `0004` drops `amount`, `session` and `verification`. Rehearse it on a copy first.
   Back up, then migrate. Undoing it needs that backup
