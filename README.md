# ViLearnest - Enterprise-Grade Learning Management System

[![Framework](https://img.shields.io/badge/Framework-Next.js%2016%20%7C%20Axum-black?logo=next.js&style=flat-square)](https://nextjs.org)
[![API](https://img.shields.io/badge/API-Rust-orange?logo=rust&style=flat-square)](https://www.rust-lang.org)
[![Database](https://img.shields.io/badge/Database-PostgreSQL-blue?logo=postgresql&style=flat-square)](https://www.postgresql.org)
[![Styling](https://img.shields.io/badge/Styling-Tailwind%20CSS%20v4-blueviolet?logo=tailwindcss&style=flat-square)](https://tailwindcss.com)
[![Payments](https://img.shields.io/badge/Payments-Stripe-635bff?logo=stripe&style=flat-square)](https://stripe.com)
[![Linter](https://img.shields.io/badge/Linter-Biome-yellow?style=flat-square)](https://biomejs.dev)
[![Test](https://img.shields.io/badge/Test-Jest-red?logo=jest&style=flat-square)](https://jestjs.io)

A **Learning Management System (LMS)**: a **Next.js 16 (React 19)** web app and one **Rust (Axum)** API, in one repository.

---

## 🏗️ System Architecture

The browser only knows the web app. The web app passes `/api` on to the Rust API, so the session cookie belongs to one domain.

```mermaid
graph TD
    UI["Client Components"] -->|"/api, typed client"| P["Next.js proxy"]
    P -->|signed visitor address| API["Rust API (Axum, port 5000)"]
    SC["Server Components"] -->|cookie passed on| API
    API -->|SQLx| DB[("PostgreSQL")]
    API --> Stripe["Stripe"]
    API -->|presigned uploads| S3["S3-compatible storage"]
    API --> Mail["Resend"]
    API --> OAuth["Google, GitHub"]
```

The API follows Clean Architecture, one crate per layer, so that the compiler refuses a dependency in the wrong direction:

```
http ──► application ──► domain
  └────► infra ────────► domain
```

---

## 🔥 Key Features

### 🎓 For Students & Learners
*   **Interactive Classroom:** Stream responsive video lessons and access beautifully formatted rich-text descriptions.
*   **Real-time Progress Tracking:** Keep track of completed lessons with dynamic visual progress bars.
*   **Gamified Milestones:** Animated `canvas-confetti` celebrations trigger upon course completion to increase student engagement.
*   **Sleek Student Dashboard:** View enrolled courses, completion percentages, total learning achievements, and resume courses with one click.
*   **Premium Visual Aesthetics:** Beautiful dark mode support, subtle micro-animations, glassmorphic headers, and dynamic responsive layouts.

### 🛠️ For Administrators & Instructors
*   **Intuitive Drag-and-Drop builder:** Effortlessly reorder course chapters and lessons using a smooth drag-and-drop workflow powered by `@dnd-kit`.
*   **TipTap Rich Text Editor:** Author professional curriculum contents with full alignment, styles, headers, and media options.
*   **Cloud Media Upload System:** Upload high-resolution cover images and video lessons straight to AWS S3 (or Cloudflare R2) using secure server-generated presigned URLs.
*   **Dynamically Synced Stripe Billing:** Set course pricing directly in the app; Stripe Price IDs are dynamically synchronized on the fly.
*   **Admin Statistics Dashboard:** Visualize platform health, user registration metrics, enrollment rates, and sales revenue analytics powered by **Recharts** graphic components.

---

## 🛠️ Complete Tech Stack

| Layer | Technology | Purpose |
| :--- | :--- | :--- |
| **Frontend Framework** | Next.js 16 (App Router), React 19, TypeScript | Server Components, SEO optimization, client-side routing. |
| **Frontend Styling** | Tailwind CSS v4, PostCSS | Modern utility styling and responsive components. |
| **Frontend UI/UX** | shadcn/ui, Radix UI, `@dnd-kit`, TipTap | Accessible widgets, drag-and-drop course builder, rich-text editor. |
| **API** | Rust, Axum, utoipa | One server; its OpenAPI document gives the web its types. |
| **Database** | PostgreSQL, SQLx | SQL that is checked against the real schema when compiling. |
| **Sign-in** | Password, emailed codes, Google and GitHub | Sessions in the database, one locked-down cookie, limited attempts. |
| **Providers** | Stripe, S3-compatible storage, Resend | Payments, media uploads, email. |
| **Tooling** | npm workspaces, Cargo workspace, Biome, Clippy, Jest, nextest, Playwright, Bruno | Formatting, rules and tests. |

---

## 🚀 Getting Started

### 📋 Prerequisites
*   Node 24 and [rustup](https://rustup.rs): it reads the Rust version from the repository
*   Docker, for a local PostgreSQL
*   For the checks: `cargo-nextest`, `cargo-deny` and [gitleaks](https://github.com/gitleaks/gitleaks)
*   [Stripe CLI](https://docs.stripe.com/stripe-cli) (for testing payments locally)

Locally the API only needs PostgreSQL. These services make the rest work (keys go into the `.env` files below):
*   **PostgreSQL**: an app database, plus an isolated `*_test` database for integration, Bruno and browser tests.
*   **S3-compatible storage** (AWS S3, Cloudflare R2, Tigris, ...): one bucket and an access key pair, with CORS as shown in [S3 Storage Bucket Policy](#-s3-storage-bucket-policy).
*   **Stripe** (test mode): secret key and webhook signing secret.
*   **Resend**: API key and a verified sender (emails are written to the log when the key is empty).
*   **OAuth apps**: GitHub OAuth app and Google OAuth client, with callbacks `<API_BASE_URL>/api/auth/callback/github` and `.../google`.

### 💻 Step-by-Step Installation

1.  **Clone the Repository:**
    ```bash
    git clone https://github.com/doanan293/ViLearnest.git
    cd ViLearnest
    ```

2.  **Install Dependencies:**
        ```bash
    npm ci
    ```

3.  **Populate Local Environment Variables:**
    Copy each template and fill in the values; every variable is described in its file:
    ```bash
    cp apps/backend/.env.example apps/backend/.env
    cp apps/web/.env.example apps/web/.env
    ```

4.  **Start and Migrate the Database:**
    ```bash
    docker compose up -d database
    DATABASE_URL=postgres://postgres:local@localhost:5432/vilearnest cargo run --bin migrate
    ```
    Put the same address into `apps/backend/.env`.

5.  **Set Up Local Stripe Webhooks:**
    To receive payment confirmation events on your local machine, run the Stripe CLI listening daemon:
    ```bash
    stripe listen --forward-to localhost:5000/api/v1/webhooks/stripe
    ```
    Copy the outputted webhook signature secret (starts with `whsec_`) and insert it into `apps/backend/.env` as `STRIPE_WEBHOOK_SECRET`.

6.  **Run Every Check:**
    ```bash
    npm run verify
    ```
    Tests that need a database are under [Test ownership and browser verification](#test-ownership-and-browser-verification).

7.  **Run Development Servers:**
    This starts the API and the web app:
    ```bash
    npm run dev
    ```

    Open the web app at [http://localhost:3000](http://localhost:3000). The API describes itself at [http://localhost:5000/docs](http://localhost:5000/docs).

8.  **Sample Courses (optional):**
    The sample course media (`sample-courses/`, `apps/backend/sample-courses/`) is too large for git and is ignored. It will be restored from a private Kaggle dataset; until then, regenerate it with `npm run sample-courses:prepare` (needs `yt-dlp`; `ffmpeg` for full downloads), then load it with `cargo run --bin import_courses -- --help`.

### 📄 Final Report and Slides
The final report (`report.docx`) and slide decks (`*.pptx`) are not tracked in git. Download them from the [docs-2026 GitHub Release](https://github.com/doanan293/ViLearnest/releases/tag/docs-2026). The slides can be rebuilt with `node docs/presentation/build_presentation.js`.

---

## 🛠️ Adding a Feature

1. **Rules:** entities, rules and ports in `apps/backend/crates/domain/src/<feature>/`.
2. **Use case:** one struct with `execute` in `crates/application/src/<feature>/`, tested with a fake.
3. **Adapters:** SQL and providers in `crates/infra/src/`; a schema change is a new file in `apps/backend/migrations/`.
4. **Route:** in `crates/http/src/routes/`, built in `container.rs`.
5. **Types for the web:** `npm run openapi`, then `npm run openapi:types`.
6. **Web:** the feature in `apps/web/src/features/<feature>/`, calling the API with `browserApi` or `loadForPage`.

---

## 📂 Project Structure

```
├── apps/
│   ├── backend/                # The Rust API
│   │   ├── crates/{domain,application,infra,http}/
│   │   └── migrations/
│   └── web/                    # The Next.js web app
│       └── src/{app,features,components,hooks,lib,messages}/
├── packages/                   # Shared TypeScript: API client, compiler settings, checks, test data
├── bruno/                      # HTTP tests of the running API
└── docs/                       # Engineering guide, specs, plans, test notes
```

---

## 🚀 Production & Deployment Guidelines

### ⚡ Database Setup
For optimal latency, choose a serverless database provider with proximity to your web hosting region:
*   [Neon Database](https://neon.tech/) (Serverless Postgres with instantaneous branching)
*   [Supabase](https://supabase.com) (Standard relational databases)

### 📦 S3 Storage Bucket Policy
Ensure your S3 bucket (or Cloudflare R2 bucket) has appropriate CORS (Cross-Origin Resource Sharing) permissions enabled. This allows direct client-side uploads of media without overloading the backend/frontend context.

**Sample CORS configuration JSON:**
```json
[
  {
    "AllowedHeaders": ["*"],
    "AllowedMethods": ["GET", "PUT", "POST", "DELETE", "HEAD"],
    "AllowedOrigins": ["http://localhost:3000", "https://your-production-domain.com"],
    "ExposeHeaders": []
  }
]
```

### 🌐 Deploying to Production
1.  **Frontend (Next.js)**: Connect your GitHub repository to [Vercel](https://vercel.com). Configure all environment variables and build using `npm run build`.
2.  **API**: `apps/backend/Dockerfile` builds one image with the server and `migrate`. Run it on any host for containers, with the variables of `apps/backend/.env.example`; migrate first, with the direct address of the database.
3.  Set `API_BASE_URL` and the web's `PUBLIC_API_URL` to the address of the web app, `INTERNAL_API_URL` to the address of the API, and the same `PROXY_SHARED_SECRET` in both.

---

## 🤝 Contributing

The rules are in [AGENTS.md](AGENTS.md) and the
[engineering guide](docs/engineering-guide.md).

---

## 📄 License

This software is distributed under the **MIT License**. Check out the `LICENSE` file for more details.


## API business verification

Bruno requests, the standalone fixture helper, runner and coverage inventory live in `bruno/`. They
test the Rust API. [bruno/README.md](bruno/README.md) shows how to start it, run the suites and
recover interrupted runs; earlier results are in [the verification record](docs/testing/bruno-verification.md).

## Test ownership and browser verification

The testing stack is **nextest + Jest + Playwright + Bruno**. `cargo nextest` checks the API, Jest checks the web and the tools. Playwright checks browser journeys against the real web app and Rust API. Bruno checks HTTP workflows on a running API; its Jest tests check the tooling itself.

[AGENTS.md](AGENTS.md) has the folder map and [the engineering guide](docs/engineering-guide.md) the rules. `packages/test-support` makes and deletes the rows that Bruno and Playwright use.

```sh
npm run verify
npm run test:backend:db
npm run test:bruno:integration
npm run test:e2e:install
npm run test:e2e
```

The integration and browser commands require `TEST_DATABASE_URL` pointing to a migrated isolated PostgreSQL database with `test` in its name. They fail when it is missing. `npm test` needs no running server. Before the first run, migrate it: `DATABASE_URL=$TEST_DATABASE_URL cargo run --bin migrate`.

Playwright owns ports 5002 (API) and 3002 (web), builds both, and refuses to reuse an existing server. The journeys cover sign-up, sign-in and password reset with emailed codes, the closed admin area, the profile form, refusal of unenrolled access, and progress that is kept and stays private. Each test makes its own rows and deletes them. No email, payment or storage provider is needed.

If a browser run is forcibly terminated, use the scope from the interrupted setup/trace to recover its DB fixtures:

```sh
node packages/test-support/src/cli.ts cleanup --scope <uuid>
```

`apps/web/test-results` and `apps/web/playwright-report` are ignored local reports. Trace files can contain credentials/cookies; do not publish them without redaction. `npm run build` builds the product; `build:bruno` checks tooling separately. See [verification report](docs/testing/test-boundaries-verification.md).
