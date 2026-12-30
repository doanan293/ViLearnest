// Every rule in docs/engineering-guide.md names the check that enforces it.

export const MAX_LINES = 250;

const CHECKS = new Set([
  "biome",
  "cargo",
  "cargo-deny",
  "clippy",
  "commitlint",
  "coverage",
  "dependency-cruiser",
  "gitleaks",
  "hadolint",
  "knip",
  "repo-checks",
  "review",
  "rustfmt",
  "sqlx",
  "tsc",
]);
const TRAILING_CHECKS = /\[([^\]]+)\]\s*\|?\s*$/;

/**
 * @param {{ agents: string, guide: string }} files
 * @returns {string[]}
 */
export function checkGuide({ agents, guide }) {
  const lines = agents.split("\n").length + guide.split("\n").length;
  const wrong =
    lines > MAX_LINES ? [`AGENTS.md and the guide have ${lines} lines, limit ${MAX_LINES}`] : [];
  for (const rule of rules(guide)) {
    const names = TRAILING_CHECKS.exec(rule)?.[1]?.split(",") ?? [];
    if (names.length === 0) wrong.push(`no check at the end of: ${rule}`);
    for (const name of names.map((text) => text.trim()))
      if (!CHECKS.has(name)) wrong.push(`unknown check [${name}] in: ${rule}`);
  }
  return wrong;
}

/** Each bullet with its continuation lines, and each table body row. */
function rules(guide) {
  const found = [];
  const lines = guide.replace(/^```[\s\S]*?^```$/gm, "").split("\n");
  for (const [index, line] of lines.entries()) {
    const isHeader = /^\|[-| :]+\|$/.test(lines[index + 1] ?? "");
    if (line.startsWith("- ")) found.push(line);
    else if (/^ {2,}\S/.test(line) && found.length > 0) found.push(`${found.pop()} ${line.trim()}`);
    else if (line.startsWith("|") && !isHeader && !/^\|[-| :]+\|$/.test(line)) found.push(line);
  }
  return found;
}
