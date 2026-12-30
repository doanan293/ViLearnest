import { spawn, spawnSync } from "node:child_process";
import { rmSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../../../..");
const { status, stderr } = spawnSync(
  process.execPath,
  [
    resolve(root, "packages/test-support/src/cli.ts"),
    "validate",
    "--scope",
    "123e4567-e89b-42d3-a456-426614174000",
  ],
  { env: process.env, encoding: "utf8" },
);
if (status !== 0) throw new Error(stderr.trim() || "A database for tests is required");

const API = "http://localhost:5002";
const WEB = "http://localhost:3002";
const PROXY_SHARED_SECRET = "e2e-only-secret-of-32-or-more-characters";

/** Like production: the browser only knows the web app, which passes `/api` on. */
const servers = {
  backend: {
    APP_ENV: "development",
    PORT: "5002",
    DATABASE_URL: process.env.TEST_DATABASE_URL,
    FRONTEND_URL: WEB,
    API_BASE_URL: WEB,
    PROXY_SHARED_SECRET,
  },
  web: {
    NODE_ENV: "production",
    EXPOSE_TESTING_API: "1",
    PUBLIC_API_URL: WEB,
    INTERNAL_API_URL: API,
    PROXY_SHARED_SECRET,
    NEXT_PUBLIC_STORAGE_URL: "http://localhost:9000/mock-bucket",
  },
};

let active;
let stopping = false;
for (const signal of ["SIGINT", "SIGTERM"])
  process.on(signal, () => {
    stopping = true;
    if (active?.pid) active.kill(signal);
  });
async function run(command, args, cwd, variables) {
  const child = spawn(command, args, {
    cwd,
    env: { ...process.env, ...variables },
    stdio: "inherit",
  });
  active = child;
  const code = await new Promise((resolveExit, reject) => {
    child.once("error", reject);
    child.once("exit", (exitCode, signal) => resolveExit(exitCode ?? (signal ? 1 : 0)));
  });
  active = undefined;
  if (code !== 0 && !stopping) throw new Error(`E2E server process exited with status ${code}`);
  return !stopping;
}
async function main() {
  const name = process.argv[2];
  if (name === "backend") {
    await run(resolve(root, "apps/backend/target/debug/backend-http"), [], root, servers.backend);
  } else if (name === "web") {
    const next = createRequire(import.meta.url).resolve("next/dist/bin/next");
    const cwd = resolve(root, "apps/web");
    // A build with other settings leaves modules here that lack `EXPOSE_TESTING_API`.
    rmSync(resolve(cwd, ".next/cache/webpack"), { recursive: true, force: true });
    if (await run(process.execPath, [next, "build", "--webpack"], cwd, servers.web)) {
      await run(
        process.execPath,
        [next, "start", "-p", "3002", "-H", "localhost"],
        cwd,
        servers.web,
      );
    }
  } else throw new Error("Choose backend or web");
}
main().catch((error) => {
  console.error(error.message);
  process.exitCode = 1;
});
