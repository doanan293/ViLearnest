// Rules on settings and files that no popular tool covers.

const MAX_BYTES = 2_000_000;
/** Set by the platform, not by a person. */
const PLATFORM_VARIABLES = new Set(["CI", "NODE_ENV"]);
const PROCESS_ENV = /process\.env\.([A-Z][A-Z0-9_]*)/g;
const ENV_SCHEMA_KEY = /^\s+([A-Z][A-Z0-9_]*):/gm;
const RUST_FIELD = /^\s+pub (\w+):/gm;

/**
 * @param {{ examplePath: string, example: string, sources: { path: string, text: string }[] }} input
 * @returns {string[]}
 */
export function checkEnvExample({ examplePath, example, sources }) {
  const listed = new Set([...example.matchAll(/^([A-Z][A-Z0-9_]*)=/gm)].map(([, name]) => name));
  return sources.flatMap(({ path, text }) =>
    [...new Set(variablesIn(path, text))]
      .filter((name) => !listed.has(name) && !PLATFORM_VARIABLES.has(name))
      .map((name) => `${examplePath}: add ${name}, read by ${path}`),
  );
}

function variablesIn(path, text) {
  const names = (pattern) => [...text.matchAll(pattern)].map(([, name]) => name);
  if (path.endsWith(".rs")) return names(RUST_FIELD).map((name) => name.toUpperCase());
  return [...names(PROCESS_ENV), ...(path.endsWith("/env.ts") ? names(ENV_SCHEMA_KEY) : [])];
}

/**
 * @param {{ path: string, bytes: number }[]} files
 * @returns {string[]}
 */
export function checkFileSizes(files) {
  return files
    .filter(({ bytes }) => bytes > MAX_BYTES)
    .map(({ path }) => `${path}: larger than 2 MB, keep it outside the repository`);
}
