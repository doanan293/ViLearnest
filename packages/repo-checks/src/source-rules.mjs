// Rules on source text that Biome, Clippy and dependency-cruiser do not cover.

const TS_ESCAPE = /(?:\/\/|\/\*)\s*(biome-ignore|@ts-ignore|@ts-nocheck|@ts-expect-error)/;
const RUST_ESCAPE = /^\s*#!?\[(?:cfg_attr\(.*)?(?:allow|expect)\(/;
const RUST_STATIC = /^\s*(?:pub(?:\([^)]*\))?\s+)?static\s/;
const CRATE_FILE = /^apps\/([^/]+)\/crates\/([^/]+)\/src\/(?:([^/]+)\/)?/;
const TEST_FILE = /(?:^|\/)tests\/|\.(?:test|spec)\.[cm]?[jt]sx?$/;
const JSDOC_EXPORT =
  /^export (?:(?:default )?(?:async )?(?:function|class)\b|const \w+ = (?:async )?(?:function\b|\w+ =>|\($|\(.*\).*=>))/;
const NEEDS_JSDOC =
  /^packages\/[^/]+\/src\/|^apps\/web\/src\/(?:features\/[^/]+\/)?(?:lib|hooks)\//;
/** A `//` comment that ends like a statement: `;`, or a keyword line that opens a block. */
const COMMENTED_CODE =
  /^\s*\/\/(?!\/)\s*(?:(?:import|export|const|let|return|use|pub|await)\b.*;|[\w.$]+\(.*\)\??;|(?:if|for|while|fn|function|match)\b.*\{)\s*$/;
const USE_CASE_FILE = /^apps\/[^/]+\/crates\/application\/src\/[^/]+\/(?!mod\.rs$)[^/]+\.rs$/;
const RULE_LAYERS = new Set(["domain", "application"]);
/** Numbers that need no name. */
const PLAIN_NUMBERS = new Set(["0", "1", "2"]);
const NUMBER = /(?<![\w.])\d[\d_]*(?:\.\d+)?/g;
const FEATURE_LAYERS = new Set(["application", "infra"]);

/**
 * @param {{ path: string, text: string }[]} files
 * @returns {{ file: string, line: number, rule: string, message: string }[]}
 */
export function checkSource(files) {
  const features = featureFolders(files);
  return files.flatMap((file) => [...wholeFileRules(file), ...lineRules(file, features)]);
}

function lineRules({ path, text }, features) {
  const check = path.endsWith(".rs") ? rustRules(path, features) : typescriptRule(path);
  return text.split("\n").flatMap((line, index) =>
    [...check(line), ...commentedCode(line)].map(([rule, message]) => ({
      file: path,
      line: index + 1,
      rule,
      message,
    })),
  );
}

function wholeFileRules({ path, text }) {
  if (path.endsWith(".rs")) return [...useCaseShape(path, text), ...magicNumbers(path, text)];
  return NEEDS_JSDOC.test(path) ? missingJsdoc(path, text) : [];
}

function useCaseShape(path, text) {
  if (!USE_CASE_FILE.test(path) || text.trim() === "") return [];
  if (/^pub struct /m.test(text) && /^\s+pub (?:async )?fn execute\(/m.test(text)) return [];
  const message = "a use case is a struct with an `execute` method";
  return [{ file: path, line: 1, rule: "use-case-shape", message }];
}

/** Business limits need a name. Tests, constants, attributes, strings and comments are left out. */
function magicNumbers(path, text) {
  if (!RULE_LAYERS.has(CRATE_FILE.exec(path)?.[2])) return [];
  const [product] = text.split("#[cfg(test)]");
  return product.split("\n").flatMap((line, index) => {
    if (/^\s*(?:pub(?:\([^)]*\))?\s+)?const\s|^\s*#!?\[/.test(line)) return [];
    const code = line.replace(/"(?:\\.|[^"\\])*"/g, "").replace(/\/\/.*/, "");
    const found = (code.match(NUMBER) ?? []).find((number) => !PLAIN_NUMBERS.has(number));
    if (!found) return [];
    return [
      { file: path, line: index + 1, rule: "magic-number", message: `name ${found} in a const` },
    ];
  });
}

function missingJsdoc(path, text) {
  const lines = text.split("\n");
  return lines.flatMap((line, index) => {
    if (!JSDOC_EXPORT.test(line) || lines[index - 1]?.trimEnd().endsWith("*/")) return [];
    return [{ file: path, line: index + 1, rule: "jsdoc", message: "say what it does and throws" }];
  });
}

function commentedCode(line) {
  return COMMENTED_CODE.test(line) ? [["commented-code", "delete it, Git remembers it"]] : [];
}

function typescriptRule(path) {
  const isTest = TEST_FILE.test(path);
  return (text) => {
    const found = TS_ESCAPE.exec(text)?.[1];
    if (!found || (found === "@ts-expect-error" && isTest)) return [];
    return [["escape-hatch", `${found} is not allowed: fix the code`]];
  };
}

function rustRules(path, features) {
  const [, service, layer, feature] = CRATE_FILE.exec(path) ?? [];
  const siblings = [...(features.get(`${service}/${layer}`) ?? [])].filter(
    (name) => name !== feature,
  );
  const sibling =
    FEATURE_LAYERS.has(layer) && feature && siblings.length > 0
      ? new RegExp(`\\bcrate::\\{?\\s*(${siblings.join("|")})\\b`)
      : undefined;
  const isCompositionRoot = path.endsWith("/http/src/container.rs");

  return (text) => {
    const found = [];
    if (RUST_ESCAPE.test(text))
      found.push(["escape-hatch", "silencing a lint is not allowed: fix the code"]);
    if (layer && RUST_STATIC.test(text))
      found.push(["global-state", "build it in container.rs and pass it in"]);
    const other = sibling?.exec(text)?.[1];
    if (other)
      found.push([
        "same-layer-import",
        `${feature} must not use ${other}: share it through domain`,
      ]);
    if (layer === "http" && !isCompositionRoot && text.includes(`${service}_infra`))
      found.push(["composition-root", "only container.rs may use the infra crate"]);
    return found;
  };
}

function featureFolders(files) {
  const features = new Map();
  for (const { path } of files) {
    const [, service, layer, feature] = CRATE_FILE.exec(path) ?? [];
    if (!feature) continue;
    const key = `${service}/${layer}`;
    features.set(key, (features.get(key) ?? new Set()).add(feature));
  }
  return features;
}
