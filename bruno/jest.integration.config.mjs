import unitConfig from "./jest.config.mjs";

/** @type {import("jest").Config} */
export default {
  ...unitConfig,
  setupFiles: ["<rootDir>/backend/tests/support/integration.setup.ts"],
  testMatch: ["<rootDir>/bruno/tests/integration/**/*.test.ts"],
  testPathIgnorePatterns: ["/node_modules/"],
};
