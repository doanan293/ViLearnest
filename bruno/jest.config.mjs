import { fileURLToPath } from "node:url";

/** @type {import("jest").Config} */
export default {
  rootDir: "..",
  setupFiles: ["<rootDir>/bruno/tests/jest.setup.ts"],
  testEnvironment: "node",
  extensionsToTreatAsEsm: [".ts"],
  moduleNameMapper: { "^(\\.{1,2}/.*)\\.js$": "$1" },
  transform: {
    "^.+\\.ts$": [
      fileURLToPath(import.meta.resolve("@swc/jest")),
      { jsc: { parser: { syntax: "typescript" }, target: "es2024" }, module: { type: "es6" } },
    ],
  },
  testMatch: ["<rootDir>/bruno/tests/**/*.test.ts"],
  testPathIgnorePatterns: ["/integration/"],
  testTimeout: 30000,
  maxWorkers: 1,
};
