import { describe, expect, it } from "@jest/globals";
import { checkSource } from "../src/source-rules.mjs";

const CRATES = "apps/backend/crates";

function rulesFor(path, text) {
  return checkSource([{ path, text }]).map((violation) => violation.rule);
}

describe("escape hatches", () => {
  it.each([
    ["apps/web/src/a.ts", "// biome-ignore lint/x: reason"],
    ["apps/web/src/a.tsx", "{/* biome-ignore lint/x: reason */}"],
    ["apps/web/src/a.ts", "// @ts-ignore"],
    ["apps/web/src/a.ts", "// @ts-nocheck"],
    ["apps/web/src/a.ts", "// @ts-expect-error reason"],
    [`${CRATES}/domain/src/lib.rs`, "#[allow(dead_code)]"],
    [`${CRATES}/domain/src/lib.rs`, "#![allow(dead_code)]"],
    [`${CRATES}/domain/src/lib.rs`, '#[expect(dead_code, reason = "later")]'],
    [`${CRATES}/domain/src/lib.rs`, "#[cfg_attr(test, allow(dead_code))]"],
  ])("rejects %s: %s", (path, text) => {
    expect(rulesFor(path, text)).toEqual(["escape-hatch"]);
  });

  it("allows @ts-expect-error in tests only", () => {
    expect(rulesFor("apps/web/tests/a.test.ts", "// @ts-expect-error reason")).toEqual([]);
  });

  it("reports the line", () => {
    const [violation] = checkSource([{ path: "apps/web/src/a.ts", text: "a;\n// @ts-ignore\n" }]);
    expect(violation).toMatchObject({ file: "apps/web/src/a.ts", line: 2 });
  });
});

describe("Rust layers", () => {
  const files = [
    { path: `${CRATES}/application/src/courses/get_course.rs`, text: "" },
    { path: `${CRATES}/application/src/payments/mod.rs`, text: "" },
  ];

  it("rejects one feature using another in the same layer", () => {
    const wrong = {
      path: `${CRATES}/application/src/courses/mod.rs`,
      text: "use crate::payments::Charge;",
    };
    expect(checkSource([...files, wrong]).map((violation) => violation.rule)).toEqual([
      "same-layer-import",
    ]);
  });

  it("allows a feature to use its own modules", () => {
    const right = {
      path: `${CRATES}/application/src/courses/mod.rs`,
      text: "use crate::courses::get_course::GetCourse;",
    };
    expect(checkSource([...files, right])).toEqual([]);
  });

  it("lets only container.rs use infra", () => {
    const text = "use backend_infra::postgres::Courses;";
    expect(rulesFor(`${CRATES}/http/src/routes/courses.rs`, text)).toEqual(["composition-root"]);
    expect(rulesFor(`${CRATES}/http/src/container.rs`, text)).toEqual([]);
  });

  it("rejects global state", () => {
    const text = "static POOL: OnceLock<Pool> = OnceLock::new();";
    expect(rulesFor(`${CRATES}/infra/src/lib.rs`, text)).toEqual(["global-state"]);
    expect(rulesFor(`${CRATES}/domain/src/lib.rs`, "const LIMIT: u32 = 5;")).toEqual([]);
    expect(rulesFor(`${CRATES}/domain/src/lib.rs`, "fn name() -> &'static str {}")).toEqual([]);
  });
});

describe("Rust use cases", () => {
  const path = `${CRATES}/application/src/courses/get_course.rs`;
  const useCase =
    "pub struct GetCourse {}\nimpl GetCourse {\n    pub async fn execute(&self) {}\n}";

  it("needs a struct with an execute method in every use case file", () => {
    expect(rulesFor(path, "pub async fn get_course() {}")).toEqual(["use-case-shape"]);
    expect(rulesFor(path, useCase)).toEqual([]);
    expect(rulesFor(`${CRATES}/application/src/courses/mod.rs`, "pub mod get_course;")).toEqual([]);
  });
});

describe("magic numbers in Rust rules", () => {
  const path = `${CRATES}/domain/src/accounts/code.rs`;

  it.each(["if attempts > 3 {", "Duration::minutes(5)", "price * 100", "let rate = 0.25;"])(
    "rejects %s",
    (text) => expect(rulesFor(path, text)).toEqual(["magic-number"]),
  );

  it.each([
    "const MAX_ATTEMPTS: u32 = 3;",
    "pub const LIMIT: usize = 5 * 1024;",
    "if count == 0 {",
    "position + 1",
    'let text = "room 101"; // about 40 people',
    "fn cents(value: i64) -> u32 {",
    "#[validate(length(max = 100))]",
    "#[cfg(test)]\nmod tests { fn a() { b(42) } }",
  ])("allows %s", (text) => expect(rulesFor(path, text)).toEqual([]));

  it("leaves adapters and routes to review", () => {
    expect(rulesFor(`${CRATES}/http/src/router.rs`, "timeout(30)")).toEqual([]);
  });
});

describe("JSDoc in packages", () => {
  const path = "packages/api-client/src/client.ts";

  it.each([
    "export function a() {}",
    "export async function a() {}",
    "export class A {}",
    "export const a = () => {",
    "export const a = async (b, c) => b(c);",
    "export const a = b => b;",
    "export const a = function () {",
    "export const a = (",
  ])("rejects %s without a comment", (text) => {
    expect(rulesFor(path, text)).toEqual(["jsdoc"]);
    expect(rulesFor(path, `/** Does it. */\n${text}`)).toEqual([]);
    expect(rulesFor("apps/web/src/components/a.ts", text)).toEqual([]);
  });
});

describe("JSDoc on values", () => {
  it.each([
    "export const LIMIT = 5;",
    "export const area = (2 + 3) * LIMIT;",
    "export const a = b();",
  ])("is not needed on %s", (text) =>
    expect(rulesFor("packages/api-client/src/client.ts", text)).toEqual([]),
  );
});

describe("commented-out code", () => {
  it.each([
    ["apps/web/src/a.ts", '// import { a } from "./a";'],
    ["apps/web/src/a.ts", "  // return value;"],
    ["apps/web/src/a.ts", "// if (ready) {"],
    [`${CRATES}/domain/src/a.rs`, "// let total = price * count;"],
    [`${CRATES}/domain/src/a.rs`, "    // foo.bar(x)?;"],
  ])("rejects %s: %s", (path, text) => expect(rulesFor(path, text)).toEqual(["commented-code"]));

  it.each([
    "// Format: { THEME_NAME: CSS_SELECTOR }",
    "// A new submit attempt switches the tab; typing does not.",
    'const url = "https://example.com/a;";',
    "/// let a = 1;",
  ])("allows %s", (text) => expect(rulesFor("apps/web/src/a.ts", text)).toEqual([]));
});

describe("JSDoc in the web", () => {
  it.each(["apps/web/src/lib/a.ts", "apps/web/src/features/users/hooks/use-a.ts"])(
    "is needed on functions in %s",
    (path) => {
      expect(rulesFor(path, "export function useA() {}")).toEqual(["jsdoc"]);
      expect(rulesFor(path, "/** Loads it. */\nexport function useA() {}")).toEqual([]);
    },
  );

  it("is not needed on components", () => {
    const text = "export function Card() {}";
    expect(rulesFor("apps/web/src/features/users/components/Card.tsx", text)).toEqual([]);
  });
});
