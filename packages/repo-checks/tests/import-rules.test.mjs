import { mkdir, mkdtemp, realpath, rm, symlink, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { afterEach, beforeEach, expect, it } from "@jest/globals";
import { findImportViolations } from "../src/import-rules.mjs";

const REPO = resolve(import.meta.dirname, "../../..");
const VALUE = "export const value = 1;\n";
let root;

beforeEach(async () => {
  root = await realpath(await mkdtemp(join(tmpdir(), "import-rules-")));
  await symlink(join(REPO, "node_modules"), join(root, "node_modules"));
  await put({
    "package.json": "{}",
    "apps/web/package.json": '{"dependencies":{"react":"1"},"devDependencies":{"jest":"1"}}',
    "apps/web/tsconfig.json": '{"compilerOptions":{"paths":{"@/*":["./src/*"]}}}',
    "apps/web/src/features/courses/index.ts": 'export { value } from "./lib/value";\n',
    "apps/web/src/features/courses/lib/value.ts": VALUE,
    "apps/web/src/app/data.ts": VALUE,
    "apps/web/tests/helper.ts": VALUE,
    "apps/backend/scripts/value.ts": VALUE,
    "bruno/tooling/value.ts": VALUE,
  });
});

afterEach(() => rm(root, { recursive: true, force: true }));

async function put(files) {
  for (const [path, text] of Object.entries(files)) {
    await mkdir(dirname(join(root, path)), { recursive: true });
    await writeFile(join(root, path), text);
  }
}

it.each([
  ["feature-entry", "apps/web/src/app/page.ts", "@/features/courses/lib/value"],
  ["feature-entry", "apps/web/src/features/users/a.ts", "@/features/courses/lib/value"],
  ["shared-below-features", "apps/web/src/lib/a.ts", "@/features/courses"],
  ["shared-below-features", "apps/web/src/components/ui/a.ts", "@/features/courses"],
  ["features-below-app", "apps/web/src/features/users/a.ts", "@/app/data"],
  ["no-tests-in-product", "apps/web/src/a.ts", "../tests/helper"],
  ["workspace-boundary", "apps/web/src/a.ts", "../../backend/scripts/value"],
  ["workspace-boundary", "apps/web/src/a.ts", "../../../bruno/tooling/value"],
  ["declared-packages", "apps/web/src/a.ts", "zod"],
  ["no-dev-packages", "apps/web/src/a.ts", "jest"],
])("%s rejects %s importing %s", async (rule, file, target) => {
  await put({ [file]: `import { value } from "${target}";\nexport const copy = value;\n` });
  const found = await findImportViolations(root, ["apps/web"]);
  expect(found).toEqual([expect.objectContaining({ rule, from: file })]);
});

it("counts type-only imports", async () => {
  const text =
    'import type { value } from "@/features/courses/lib/value";\nexport type A = typeof value;\n';
  await put({ "apps/web/src/app/page.ts": text });
  expect(await findImportViolations(root, ["apps/web"])).toHaveLength(1);
});

it("rejects a cycle", async () => {
  await put({
    "apps/web/src/lib/a.ts": 'import { b } from "./b";\nexport const a = () => b;\n',
    "apps/web/src/lib/b.ts": 'import { a } from "./a";\nexport const b = () => a;\n',
  });
  const found = await findImportViolations(root, ["apps/web"]);
  expect(new Set(found.map((violation) => violation.rule))).toEqual(new Set(["no-cycle"]));
});

it("accepts imports that follow the rules", async () => {
  await put({
    "apps/web/src/app/page.ts":
      'import { value } from "@/features/courses";\nexport default value;\n',
  });
  expect(await findImportViolations(root, ["apps/web"])).toEqual([]);
});
