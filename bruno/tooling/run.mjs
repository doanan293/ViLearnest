import { mkdir, readFile, writeFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { parseEnvironment } from "@usebruno/filestore";
import { cleanupRun, runSuites, selectSuites } from "./runner.mjs";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const RUN_ID = /^[0-9a-f]{8}-[0-9a-f]{4}-[1-8][0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/i;

function option(args, name, fallback) {
  const index = args.indexOf(name);
  return index < 0 ? fallback : args[index + 1];
}

async function readSettings(args) {
  const env = option(args, "--env", "local");
  const collectionDir = resolve(option(args, "--collection-dir", join(root, "bruno")));
  const file = await readFile(join(collectionDir, "environments", `${env}.bru`), "utf8");
  const enabled = parseEnvironment(file, { format: "bru" }).variables.filter(
    (variable) => variable.enabled !== false,
  );
  const variables = Object.fromEntries(enabled.map(({ name, value }) => [name, value]));
  return {
    env,
    collectionDir,
    baseUrl: option(args, "--base-url", variables.baseUrl),
    helperUrl: option(args, "--helper-url", variables.helperUrl),
    helperToken: process.env.BRUNO_DESKTOP_HELPER_TOKEN || variables.brunoDesktopHelperToken,
    reportDir: resolve(option(args, "--report-dir", join(root, ".bruno-reports"))),
  };
}

async function runCleanup(args, settings) {
  const runId = option(args, "--run-id", "");
  const suite = option(args, "--suite");
  const isStateful = suite !== "system" && selectSuites("all").includes(suite);
  if (!RUN_ID.test(runId) || !isStateful) throw new Error("Cleanup requires a valid RunRef");
  const result = await cleanupRun({ runId, suite }, settings);
  console.log(
    `Cleanup ${suite}/${runId}: ${result.remaining.length} retryable resources; ${result.retained.length} retained provider history records.`,
  );
  if (result.remaining.length) console.log(result.remaining.join("\n"));
  process.exitCode = result.remaining.length ? 1 : 0;
  return result;
}

const requestsOf = (suite) => suite.report?.requests ?? [];

function printSuite(suite) {
  const run = suite.runRef ? `; run ${suite.runRef.runId}` : "";
  console.log(
    `${suite.suite}: ${suite.outcome}; ${requestsOf(suite).length} request results; cleanup remaining ${suite.cleanupRemaining.length}; retained history ${suite.retained.length}${run}`,
  );
  for (const request of requestsOf(suite))
    if (request.outcome === "failed") console.log(`  Failed: ${request.file}`);
  if (suite.recovery) console.log(`Recovery: ${suite.recovery}`);
}

/** Saves this run, and the last known outcome of every request for the coverage report. */
async function saveResult(result, reportDir) {
  const save = (name, value) =>
    writeFile(join(reportDir, name), `${JSON.stringify(value, null, 2)}\n`, { mode: 0o600 });
  await mkdir(reportDir, { recursive: true, mode: 0o700 });
  await save("last-run.json", { date: new Date().toISOString(), ...result });
  const earlier = await readFile(join(reportDir, "evidence.json"), "utf8")
    .then(JSON.parse)
    .catch(() => ({}));
  const latest = result.results
    .flatMap(requestsOf)
    .map((request) => [request.file.replace(/\.bru$/, ""), request.outcome]);
  await save("evidence.json", { ...earlier, ...Object.fromEntries(latest) });
}

export async function main(args = process.argv.slice(2)) {
  const selection = args[0] && !args[0].startsWith("--") ? args[0] : "all";
  const settings = await readSettings(args);
  if (selection === "cleanup") return runCleanup(args, settings);

  const controller = new AbortController();
  const interrupt = () => {
    console.log("Stopping current suite and cleaning its owned run...");
    controller.abort();
  };
  process.once("SIGINT", interrupt);
  process.once("SIGTERM", interrupt);
  try {
    const suites = selectSuites(selection);
    console.log(`Running Bruno: ${suites.join(", ")}`);
    const result = await runSuites({ ...settings, suites, signal: controller.signal });
    for (const suite of result.results) printSuite(suite);
    await saveResult(result, settings.reportDir);
    process.exitCode = result.exitCode;
    return result;
  } finally {
    process.removeListener("SIGINT", interrupt);
    process.removeListener("SIGTERM", interrupt);
  }
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  main().catch(() => {
    console.error(
      "Bruno runner failed. Check the selected environment, helper availability and CLI configuration.",
    );
    process.exitCode = 1;
  });
}
