import base from "../bruno/jest.config.mjs";
export default {
  ...base,
  rootDir: "..",
  setupFiles: ["<rootDir>/tests/integration/setup.ts"],
  testMatch: ["<rootDir>/tests/integration/*.test.ts", "<rootDir>/bruno/tests/integration/*.test.ts"],
  testPathIgnorePatterns: [],
};
