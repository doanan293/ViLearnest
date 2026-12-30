// Runs every repository check. `--imports` runs only the import rules, for the pre-commit hook.
import { execFileSync, spawnSync } from "node:child_process";
import { existsSync, readFileSync, statSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { checkGuide } from "./guide-rules.mjs";
import { findImportViolations } from "./import-rules.mjs";
import { compareWithLegacy } from "./legacy-rules.mjs";
import { checkCrates, checkVersions } from "./manifest-rules.mjs";
import { checkEnvExample, checkFileSizes } from "./repository-rules.mjs";
import { checkSource } from "./source-rules.mjs";
import { checkStatements } from "./statement-rules.mjs";

const ROOT = resolve(import.meta.dirname, "../../..");
const SOURCE = /\.(?:rs|[cm]?[jt]sx?)$/;
// `backend/` is deleted when the Rust API replaces it. The rule tests contain bad examples.
const SKIPPED = /^(?:backend|\.agents|\.claude|packages\/repo-checks\/tests)\//;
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
  const found = [...checkSource(sources), ...checkStatements(sources)];
  const isOldWeb = ({ file, rule }) => rule === "jsdoc" && file.startsWith("apps/web/");
  const undocumented = found.filter(isOldWeb).map(({ file }) => `jsdoc: ${file}`);
  return [
    ...found
      .filter((item) => !isOldWeb(item))
      .map(({ file, line, rule, message }) => `${file}:${line} ${rule}: ${message}`),
    ...compareWithLegacy(undocumented, readJson("packages/repo-checks/legacy-jsdoc.json")),
  ];
}

function settingsProblems(sources) {
  const isWeb = ({ path }) => /^apps\/web\/(?:src\/|next\.config)/.test(path);
  const isApi = ({ path }) => path === "services/api/crates/http/src/settings.rs";
  return [
    ["apps/web/.env.example", isWeb],
    ["services/api/.env.example", isApi],
  ].flatMap(([examplePath, isReader]) =>
    checkEnvExample({ examplePath, example: read(examplePath), sources: sources.filter(isReader) }),
  );
}

function crateProblems() {
  const metadata = JSON.parse(
    run("cargo", ["metadata", "--no-deps", "--format-version=1", "--locked"]),
  );
  const crates = metadata.packages.map(({ name, manifest_path: manifest, dependencies }) => {
    const [, service, layer] = /services\/([^/]+)\/crates\/([^/]+)\//.exec(manifest) ?? [];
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

/** Old web files break some lint rules: `biome.json` lists them with level "warn". */
function lintProblems() {
  const args = ["biome", "lint", "--max-diagnostics=none", "--reporter=json", "."];
  const { stdout } = spawnSync("npx", args, { cwd: ROOT, encoding: "utf8", maxBuffer: MAX_OUTPUT });
  const { diagnostics } = JSON.parse(stdout.slice(stdout.indexOf("{")));
  const found = diagnostics
    .filter(({ severity }) => severity === "warning")
    .map(({ category, location }) => `${category} ${location.path.file ?? location.path}`);
  const listed = readJson("biome.json").overrides.flatMap(({ includes, linter }) =>
    Object.entries(linter.rules).flatMap(([group, rules]) =>
      Object.entries(rules)
        .filter(([, rule]) => rule === "warn" || rule.level === "warn")
        .flatMap(([rule]) =>
          includes.map((path) => `lint/${group}/${rule} ${path.replaceAll("\\", "")}`),
        ),
    ),
  );
  return compareWithLegacy(found, listed);
}

async function importProblems() {
  const violations = await findImportViolations(ROOT, ["apps/web", "bruno", "packages"]);
  const found = violations.map(({ rule, from, to }) => `${rule}: ${from} -> ${to}`);
  return compareWithLegacy(found, readJson("packages/repo-checks/legacy-imports.json"));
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
    ...lintProblems(),
    ...(await importProblems()),
  ];
}

const problems = process.argv.includes("--imports") ? await importProblems() : await allProblems();
for (const problem of problems) console.error(problem);
console.log(`Repository checks: ${problems.length} problem(s)`);
process.exitCode = problems.length > 0 ? 1 : 0;
