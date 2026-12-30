// Import boundaries of the TypeScript code, checked by dependency-cruiser.
import { existsSync } from "node:fs";
import { join } from "node:path";
import { cruise } from "dependency-cruiser";
import extractTSConfig from "dependency-cruiser/config-utl/extract-ts-config";

const WEB = "apps/web";
const SRC = `^${WEB}/src/`;
const SHARED = `${SRC}(?:components|hooks|lib|i18n)/`;
const TESTS = `^${WEB}/tests/|^${WEB}/src/test-utils/`;

const forbidden = [
  { name: "no-cycle", from: {}, to: { circular: true } },
  {
    name: "workspace-boundary",
    from: { path: `^(?:${WEB}|packages)/` },
    to: { path: "^(?:backend|apps/backend|bruno)/" },
  },
  { name: "packages-below-apps", from: { path: "^packages/" }, to: { path: `^${WEB}/` } },
  { name: "no-tests-in-product", from: { path: SRC, pathNot: TESTS }, to: { path: TESTS } },
  {
    name: "feature-entry",
    from: { path: SRC, pathNot: `${SRC}features/` },
    to: { path: `${SRC}features/[^/]+/`, pathNot: `${SRC}features/[^/]+/(?:index|server)\\.tsx?$` },
  },
  {
    name: "feature-entry",
    from: { path: `${SRC}features/([^/]+)/` },
    to: {
      path: `${SRC}features/[^/]+/`,
      pathNot: [`${SRC}features/$1/`, `${SRC}features/[^/]+/(?:index|server)\\.tsx?$`],
    },
  },
  {
    name: "shared-below-features",
    from: { path: SHARED },
    to: { path: `${SRC}(?:features|app)/` },
  },
  { name: "features-below-app", from: { path: `${SRC}features/` }, to: { path: `${SRC}app/` } },
  {
    name: "declared-packages",
    from: { pathNot: "\\.config\\.[cm]?[jt]s$" },
    to: { dependencyTypes: ["npm-no-pkg", "npm-unknown"] },
  },
  {
    name: "no-dev-packages",
    from: { path: SRC, pathNot: TESTS },
    to: { dependencyTypes: ["npm-dev"], dependencyTypesNot: ["type-only"] },
  },
].map((rule) => ({ ...rule, severity: "error" }));

/**
 * @param {string} root repository root
 * @param {string[]} folders folders to check, relative to the root
 * @returns {Promise<{ rule: string, from: string, to: string }[]>}
 */
export async function findImportViolations(root, folders) {
  const config = join(root, WEB, "tsconfig.json");
  const options = {
    baseDir: root,
    combinedDependencies: false,
    doNotFollow: { path: "node_modules" },
    exclude: {
      path: "(?:^|/)(?:\\.next|coverage|test-results|playwright-report)/|next-env\\.d\\.ts$",
    },
    ruleSet: { forbidden },
    tsPreCompilationDeps: true,
    tsConfig: { fileName: config },
    validate: true,
  };
  const tsConfig = existsSync(config) ? extractTSConfig(config) : undefined;
  const { output } = await cruise(folders, options, undefined, { tsConfig });
  // The summary merges overlapping cycles, so read every edge instead.
  return output.modules.flatMap(({ source, dependencies }) =>
    dependencies.flatMap(({ resolved, rules = [] }) =>
      rules.map(({ name }) => ({ rule: name, from: source, to: resolved })),
    ),
  );
}
