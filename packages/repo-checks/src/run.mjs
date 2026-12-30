// Runs every repository check. `--imports` runs only the import rules, for the pre-commit hook.
import { execFileSync } from "node:child_process";
import { existsSync, readFileSync, statSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { checkGuide } from "./guide-rules.mjs";
import { findImportViolations } from "./import-rules.mjs";
import { checkCrates, checkVersions } from "./manifest-rules.mjs";
import { checkEnvExample, checkFileSizes } from "./repository-rules.mjs";
import { checkSource } from "./source-rules.mjs";
import { checkStatements } from "./statement-rules.mjs";

const ROOT = resolve(import.meta.dirname, "../../..");
const SOURCE = /\.(?:rs|[cm]?[jt]sx?)$/;
// The rule tests contain bad examples.
const SKIPPED = /^(?:\.agents|\.claude|packages\/repo-checks\/tests)\//;
const MAX_OUTPUT = 64 * 1024 * 1024;

const read = (path) => readFileSync(join(ROOT, path), "utf8");
const readJson = (path) => JSON.parse(read(path));

function run(command, args) {
  return execFileSync(command, args, { cwd: ROOT, encoding: "utf8", maxBuffer: MAX_OUTPUT });
}

function repositoryFiles() {
  return run("git", ["ls-files", "--cached", "--others", "--exclude-standard"])
    .split("\n")
    .filter((path) => path && !SKIPPED.test(path) && existsSync(join(ROOT, path)));
}

function readSources(files) {
  return files.filter((path) => SOURCE.test(path)).map((path) => ({ path, text: read(path) }));
}

function sourceProblems(sources) {
  return [...checkSource(sources), ...checkStatements(sources)].map(
    ({ file, line, rule, message }) => `${file}:${line} ${rule}: ${message}`,
  );
}

function settingsProblems(sources) {
  const isWeb = ({ path }) => /^apps\/web\/(?:src\/|next\.config)/.test(path);
  const isApi = ({ path }) => path === "apps/backend/crates/http/src/settings.rs";
  return [
    ["apps/web/.env.example", isWeb],
    ["apps/backend/.env.example", isApi],
  ].flatMap(([examplePath, isReader]) =>
    checkEnvExample({ examplePath, example: read(examplePath), sources: sources.filter(isReader) }),
  );
}

function crateProblems() {
  const metadata = JSON.parse(
    run("cargo", [
      "metadata",
      "--manifest-path=apps/backend/Cargo.toml",
      "--no-deps",
      "--format-version=1",
      "--locked",
    ]),
  );
  const crates = metadata.packages.map(({ name, manifest_path: manifest, dependencies }) => {
    const [, service, layer] = /apps\/([^/]+)\/crates\/([^/]+)\//.exec(manifest) ?? [];
    return {
      name,
      service,
      layer: layer ?? dirname(manifest),
      dependencies: dependencies.filter(({ kind }) => kind !== "dev").map((item) => item.name),
      inheritsLints: /^\[lints\]\s+workspace = true$/m.test(readFileSync(manifest, "utf8")),
    };
  });
  return checkCrates(crates);
}

function versionProblems(files) {
  const manifests = files.filter((path) => /(?:^|\/)package\.json$/.test(path));
  return checkVersions(manifests.map((path) => ({ path, ...readJson(path) })));
}

async function importProblems() {
  const violations = await findImportViolations(ROOT, ["apps/web", "bruno", "packages"]);
  return violations.map(({ rule, from, to }) => `${rule}: ${from} -> ${to}`);
}

async function allProblems() {
  const files = repositoryFiles();
  const sources = readSources(files);
  return [
    ...sourceProblems(sources),
    ...settingsProblems(sources),
    ...checkFileSizes(files.map((path) => ({ path, bytes: statSync(join(ROOT, path)).size }))),
    ...crateProblems(),
    ...versionProblems(files),
    ...checkGuide({ agents: read("AGENTS.md"), guide: read("docs/engineering-guide.md") }),
    ...(await importProblems()),
  ];
}

const problems = process.argv.includes("--imports") ? await importProblems() : await allProblems();
for (const problem of problems) console.error(problem);
console.log(`Repository checks: ${problems.length} problem(s)`);
process.exitCode = problems.length > 0 ? 1 : 0;
