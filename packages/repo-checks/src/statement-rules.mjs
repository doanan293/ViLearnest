// Clippy only counts lines, which punishes readable formatting, so statements are counted here the
// way Ruff (PLR0915) and Biome do. The web uses Biome's own rule.
import rust from "@ast-grep/lang-rust";
import { parse, registerDynamicLanguage } from "@ast-grep/napi";

registerDynamicLanguage({ rust });

const MAX_STATEMENTS = 50;
const NOT_STATEMENTS = new Set(["line_comment", "block_comment", "attribute_item"]);

/** Lists every Rust function with more statements than the limit. */
export function checkStatements(files) {
  return files.filter(({ path }) => path.endsWith(".rs")).flatMap(checkFile);
}

function checkFile({ path, text }) {
  const functions = parse("rust", text)
    .root()
    .findAll({ rule: { kind: "function_item" } });
  return functions.flatMap((node) => {
    const count = countStatements(node);
    if (count <= MAX_STATEMENTS) return [];
    const message = `\`${node.field("name").text()}\` has ${count} statements, the limit is ${MAX_STATEMENTS}`;
    return [
      { file: path, line: node.range().start.line + 1, rule: "too-many-statements", message },
    ];
  });
}

/** Every item directly inside a `{ }` of the function, nested blocks and the last value included. */
function countStatements(node) {
  const children = node.children();
  const own = node.kind() === "block" ? children.filter(isStatement).length : 0;
  return children.reduce((total, child) => total + countStatements(child), own);
}

function isStatement(node) {
  return node.isNamed() && !NOT_STATEMENTS.has(node.kind());
}
