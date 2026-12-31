# Release runbook

**Done on 2026-12-31.** Kept for the next deployment, for undoing this one, and to explain the settings.

Moves production from the Fastify API to the Rust API. Nothing here is automatic. Production starts with a new, empty database: accounts, enrollments and payments of the old
one are not taken along. The old database stays untouched, so the release can be undone.

## 1. Settings

Both projects on Vercel are disconnected from Git, so a push releases nothing. Leave it like that until
the release is done; `vercel git connect` joins them again. Until then, deploy from this computer with
`vercel deploy --prod --skip-domain`, try the address it prints, then `vercel promote <address>`.

Set these in the two projects. `.env.example` describes each one. The names that are new, or whose
value may have to change:

| Name | API | Web | Value |
|---|---|---|---|
| `APP_ENV` | yes | | `production` |
| `DATABASE_URL` | yes | | The new database of step 2, pooled address |
| `PROXY_SHARED_SECRET` | yes | yes | The same random text in both: `openssl rand -hex 32` |
| `API_BASE_URL` | yes | | Address of the web app |
| `PUBLIC_API_URL` | | yes | Address of the web app |
| `INTERNAL_API_URL` | | yes | Address of the API |
| `PORT` | yes | | `5000`: Vercel expects a container at port 80 unless this says otherwise |
| `NEXT_PUBLIC_STORAGE_URL` | | yes | `https://<bucket>.t3.storage.dev` |

Before changing `DATABASE_URL`, `API_BASE_URL` or `PUBLIC_API_URL`, write down the old value: undoing the
release needs it. Google and GitHub must know `<API_BASE_URL>/api/auth/callback/google` and `/github` as callbacks.
Add the new address there and keep the old one.

The names that must be there already: `FRONTEND_URL`, `AUTH_GITHUB_CLIENT_ID`,
`AUTH_GITHUB_CLIENT_SECRET`, `AUTH_GOOGLE_CLIENT_ID`, `AUTH_GOOGLE_CLIENT_SECRET`, `RESEND_API_KEY`,
`EMAIL_FROM`, `STORAGE_ACCESS_KEY_ID`, `STORAGE_SECRET_ACCESS_KEY`, `STORAGE_REGION`, `STORAGE_ENDPOINT`,
`STORAGE_BUCKET`, `STRIPE_SECRET_KEY` and
`STRIPE_WEBHOOK_SECRET`. The API and the build of the web stop and name what is missing.

## 2. The new database

Look at the old database first, in the SQL editor of Neon:

```sql
SELECT count(*) FROM "Enrollment" WHERE status = 'Active' AND amount > 0;
```

These learners paid and lose their course. Unless they are all tests, decide what they get.

Then make a new database in Neon. Do not delete the old one. Use the **direct** address of the new one,
not the pooled one:

```sh
export DATABASE_URL='<direct address of the new database>'
npm run migrate
```

In the storage bucket, look for files of type `image/svg+xml` or `text/html` below `uploads/`. The old
API accepted them from everybody. Delete them.

## 3. Hosting

| Project | Root directory | Build |
|---|---|---|
| API | `apps/backend` | Framework "Container": the `Dockerfile` there. About ten minutes |
| Web | `apps/web` | Next.js, installed with `cd ../.. && npm ci --ignore-scripts`: there is no Git for the hooks. It reads the published courses, so the new API must run before |

- Turn on the rate-limit rule of the firewall for `/api/v1/auth/*`, and bot protection
- The CORS rules of the storage bucket must allow `GET` and `PUT` from the address of the web, or no
  picture or video can be uploaded
- In Stripe, add the event `checkout.session.async_payment_succeeded` to the webhook
- Deploy a preview of the API and open `/health`, then a preview of the web that points at it

## 4. Release

1. Deploy the API and open `/health`
2. Deploy the web right after it. In between, the old web may show errors

## 5. Admin and courses

Sign up on the new web with your own address and prove it with the emailed code. Then, in the SQL editor
of the new database:

```sql
UPDATE "user" SET role = 'admin' WHERE email = '<your address>';
```

Import the sample courses from this computer. The names are those of the production storage; the import
uploads the videos there:

```sh
export APP_ENV=development DATABASE_URL='<direct address of the new database>'
export STORAGE_ACCESS_KEY_ID=... STORAGE_SECRET_ACCESS_KEY=... STORAGE_REGION=...
export STORAGE_ENDPOINT=... STORAGE_BUCKET=...
cd apps/backend
cargo run --locked --bin import_courses -- --database-host '<host in the address>' --author '<your address>'
```

A course that somebody has is never replaced, so this can run again. Close the terminal afterwards: it
holds the keys. The public pages show the courses after at most five minutes.

## 6. Try it

- Sign in with a password, with an emailed code, with Google and with GitHub
- The list of courses, one course, and a lesson of an enrolled course
- Upload a profile picture
- Change a course as an admin and see the change on its public page
- Send a test event from the Stripe dashboard and see `200` there

## Undo

In Vercel, promote the previous deployments of the API and the web. Do not build them again: the
folders of the old commit have other names. They keep the variables
they were built with; the old database is also in `OLD_DATABASE_URL` of the API project. What people did in the new database is not in the old one.

Delete the old database only when the new one has run well for some weeks.
