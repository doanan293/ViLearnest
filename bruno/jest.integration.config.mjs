import { mkdtempSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import unitConfig from "./jest.config.mjs";

/** @type {import("jest").Config} */
// The tests reuse run ids, so what an earlier run left behind must not reach them.
process.env.BRUNO_RUNS_DIR = mkdtempSync(join(tmpdir(), "bruno-runs-"));

export default {
  ...unitConfig,
  testMatch: ["<rootDir>/bruno/tests/integration/**/*.test.ts"],
  testPathIgnorePatterns: ["/node_modules/"],
};
