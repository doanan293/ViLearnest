import { spawn } from "node:child_process";
import { randomUUID } from "node:crypto";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
export const SUITE_FOLDERS = {
  system: "01-system",
  auth: "02-auth",
  profile: "03-profile",
  "public-courses": "04-public-courses",
  "admin-courses": "05-admin-courses",
  "learning-access": "06-learning-access",
  payment: "07-payment",
  storage: "08-storage",
};
export const CORE_SUITES = Object.keys(SUITE_FOLDERS).slice(0, 6);
export const SMOKE_REQUESTS = [
  "01-system/health.bru",
  "01-system/openapi-json.bru",
  "01-system/public-courses.bru",
  "03-profile/30-PROFILE-admin-anon-list.bru",
];

export function selectSuites(selection = "all") {
  if (selection === "core") return [...CORE_SUITES];
  if (selection === "all") return Object.keys(SUITE_FOLDERS);
  if (selection === "smoke") return ["smoke"];
  const suites = selection.split(",");
  if (suites.some((suite) => !SUITE_FOLDERS[suite]))
    throw new Error("Unknown Bruno suite selection");
  return suites;
}

const TEST_RESULTS = [
  "testResults",
  "assertionResults",
  "preRequestTestResults",
  "postResponseTestResults",
];

const count = (tests, status) => (tests || []).filter((test) => test.status === status).length;

function outcomeOf(result) {
  const hasFailed =
    ["fail", "error"].includes(result.status) ||
    TEST_RESULTS.some((key) => count(result[key], "fail") > 0);
  if (hasFailed) return "failed";
  return result.status === "pass" ? "passed" : "not-run";
}

function redactResult(result) {
  const file = result.test?.filename;
  const httpStatus = result.response?.status;
  return {
    file: typeof file === "string" && /^[a-zA-Z0-9_./-]+\.bru$/.test(file) ? file : "[redacted]",
    outcome: outcomeOf(result),
    httpStatus: typeof httpStatus === "number" ? httpStatus : null,
    tests: {
      passed: count(result.testResults, "pass"),
      failed: count(result.testResults, "fail"),
    },
    assertions: {
      passed: count(result.assertionResults, "pass"),
      failed: count(result.assertionResults, "fail"),
    },
  };
}

/** Keeps file names, statuses and counts. Bodies, headers and messages can hold secrets. */
export function redactReport(raw) {
  const results = (Array.isArray(raw) ? raw : [raw]).flatMap((iteration) =>
    Array.isArray(iteration?.results) ? iteration.results : [],
  );
  return { requests: results.map(redactResult) };
}

export async function cleanupRun(
  ref,
  { helperUrl = "http://127.0.0.1:5001", helperToken = "", timeoutMs = 5000 } = {},
) {
  const response = await fetch(`${helperUrl}/api/v1/bruno-desktop/runs/cleanup`, {
    method: "POST",
    headers: { "content-type": "application/json", "x-bruno-helper-token": helperToken },
    body: JSON.stringify(ref),
    signal: AbortSignal.timeout(timeoutMs),
  });
  if (!response.ok) throw new Error(`Helper cleanup failed (HTTP ${response.status})`);
  const result = await response.json();
  if (!Array.isArray(result.remaining) || !Array.isArray(result.retained))
    throw new Error("Helper cleanup result is invalid");
  return result;
}

export function runProcess({ executable, args, cwd, env, signal }) {
  return new Promise((resolveResult, reject) => {
    const child = spawn(executable, args, { cwd, env, stdio: ["ignore", "ignore", "ignore"] });
    let killTimer;
    const interrupt = () => {
      child.kill("SIGINT");
      killTimer = setTimeout(() => child.kill("SIGKILL"), 3000);
      killTimer.unref();
    };
    signal?.addEventListener("abort", interrupt, { once: true });
    if (signal?.aborted) interrupt();
    child.once("error", reject);
    child.once("close", (code) => {
      clearTimeout(killTimer);
      signal?.removeEventListener("abort", interrupt);
      resolveResult({ exitCode: code ?? (signal?.aborted ? 130 : 1) });
    });
  });
}

const DEFAULTS = {
  baseUrl: "http://localhost:5000",
  helperUrl: "http://127.0.0.1:5001",
  env: "local",
  helperToken: "",
  collectionDir: join(root, "bruno"),
  reportDir: join(root, ".bruno-reports"),
};
const CLEANUP_TIMEOUT_MS = 5000;
const INTERRUPTED = 130;

const readReport = async (path) => JSON.parse(await readFile(path, "utf8"));

async function writeReport(path, value) {
  await mkdir(dirname(path), { recursive: true, mode: 0o700 });
  await writeFile(path, `${JSON.stringify(value, null, 2)}\n`, { mode: 0o600 });
}

function cliArguments({ targets, rawPath, runRef }, { baseUrl, env, helperUrl }) {
  return [
    join(root, "node_modules/@usebruno/cli/bin/bru.js"),
    "run",
    ...targets,
    "--env",
    env,
    "--disable-cookies",
    "--bail",
    "--reporter-json",
    rawPath,
    "--reporter-skip-all-headers",
    "--reporter-skip-body",
    "--env-var",
    `baseUrl=${baseUrl}`,
    "--env-var",
    `helperUrl=${helperUrl}`,
    ...(runRef ? ["--env-var", `runId=${runRef.runId}`] : []),
  ];
}

/** Runs the requests of one suite. The raw report never outlives this function. */
async function runRequests({ targets, runRef }, settings, deps) {
  const { collectionDir, helperToken, signal } = settings;
  const failure = () => (signal?.aborted ? INTERRUPTED : 1);
  const temporary = await mkdtemp(join(tmpdir(), "andv-bruno-"));
  const rawPath = join(temporary, "raw.json");
  try {
    await writeFile(rawPath, "", { mode: 0o600 });
    const { exitCode } = await deps.runProcess({
      executable: process.execPath,
      args: cliArguments({ targets, rawPath, runRef }, settings),
      cwd: collectionDir,
      env: { ...process.env, BRUNO_DESKTOP_HELPER_TOKEN: helperToken },
      signal,
    });
    const report = await deps.readReport(rawPath).then(redactReport, () => ({ requests: [] }));
    const hasPassed =
      !signal?.aborted &&
      report.requests.length > 0 &&
      report.requests.every((request) => request.outcome !== "failed");
    return { code: exitCode || (hasPassed ? 0 : failure()), report };
  } catch {
    return { code: failure(), report: { requests: [] } };
  } finally {
    await rm(temporary, { recursive: true, force: true });
  }
}

async function cleanUp(runRef, { env, helperToken, helperUrl, signal }, deps) {
  if (!runRef) return { remaining: [], retained: [], recovery: undefined };
  const { remaining, retained } = await deps
    .cleanupRun(runRef, { helperUrl, helperToken, timeoutMs: CLEANUP_TIMEOUT_MS })
    .catch(() => ({ remaining: ["cleanup-unverified"], retained: [] }));
  const recovery =
    remaining.length || signal?.aborted
      ? `npm run test:api:cleanup -- --run-id ${runRef.runId} --suite ${runRef.suite} --env ${env}`
      : undefined;
  return { remaining, retained, recovery };
}

async function runSuite(suite, settings, deps) {
  const targets = suite === "smoke" ? SMOKE_REQUESTS : [SUITE_FOLDERS[suite]];
  if (targets.some((target) => !target)) throw new Error(`Unknown suite: ${suite}`);
  const isStateful = !["system", "smoke"].includes(suite);
  const runRef = isStateful ? { runId: randomUUID(), suite } : undefined;

  const { code, report } = await runRequests({ targets, runRef }, settings, deps);
  const { remaining, retained, recovery } = await cleanUp(runRef, settings, deps);
  const exitCode = code || (remaining.length ? 1 : 0);
  const result = {
    suite,
    runRef,
    outcome: exitCode === 0 ? "passed" : "failed",
    cleanupRemaining: remaining,
    retained,
    recovery,
    report,
  };
  const reportPath = join(settings.reportDir, `${suite}-${runRef?.runId || randomUUID()}.json`);
  try {
    await deps.writeReport(reportPath, {
      version: 1,
      date: new Date().toISOString(),
      cliVersion: "4.4.0",
      command: `bru run ${targets.join(" ")} --env ${settings.env} --disable-cookies --bail`,
      ...result,
    });
    return { exitCode, result };
  } catch {
    return {
      exitCode: exitCode || 1,
      result: { ...result, outcome: "failed", reportWriteFailed: true },
    };
  }
}

/** Runs suites one after another, and cleans up after each. */
export async function runSuites({ suites, ...options }, injected = {}) {
  const given = Object.entries(options).filter(([, value]) => value);
  const settings = { ...DEFAULTS, ...Object.fromEntries(given) };
  const deps = { runProcess, cleanupRun, readReport, writeReport, ...injected };
  const results = [];
  let exitCode = 0;
  for (const suite of suites) {
    if (settings.signal?.aborted) {
      results.push({ suite, outcome: "not-run", cleanupRemaining: [], retained: [] });
      exitCode ||= INTERRUPTED;
      continue;
    }
    const finished = await runSuite(suite, settings, deps);
    results.push(finished.result);
    exitCode ||= finished.exitCode;
  }
  return { exitCode, results };
}
