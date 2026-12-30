import { describe, expect, it } from "@jest/globals";
import { checkStatements } from "../src/statement-rules.mjs";

const PATH = "services/api/crates/domain/src/a.rs";
const check = (text) => checkStatements([{ path: PATH, text }]);
const repeat = (count, text) => Array.from({ length: count }, () => text).join("\n");
const fn = (body) => `fn busy() {\n${body}\n}`;

describe("statements per Rust function", () => {
  it("allows 50 and rejects 51", () => {
    expect(check(fn(repeat(50, "a();")))).toEqual([]);
    expect(check(`\n${fn(repeat(51, "a();"))}`)).toEqual([
      {
        file: PATH,
        line: 2,
        rule: "too-many-statements",
        message: "`busy` has 51 statements, the limit is 50",
      },
    ]);
  });

  it("counts statements, not lines", () => {
    expect(check(fn(repeat(20, "a(\n  1,\n  2,\n  3,\n);\n// why\n")))).toEqual([]);
    expect(check(fn(repeat(51, "a(); ").replaceAll("\n", "")))).toHaveLength(1);
  });

  it("counts nested blocks and the last expression", () => {
    const nested = "if x { a(); } else { for y in z { b(); } }"; // if, a, for, b
    expect(check(fn(`${repeat(12, nested)}\na();\nx`))).toEqual([]);
    expect(check(fn(`${repeat(12, nested)}\na();\nb();\nx`))).toHaveLength(1);
  });

  it("checks methods, async functions and ignores other files", () => {
    const text = `impl A { pub async fn run(&self) { ${repeat(51, "a();")} } }`;
    expect(check(text)).toHaveLength(1);
    expect(checkStatements([{ path: "a.ts", text }])).toEqual([]);
  });
});
