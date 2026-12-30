import unitConfig from "./jest.config.mjs";

/** @type {import("jest").Config} */
export default {
  ...unitConfig,
  testMatch: ["<rootDir>/bruno/tests/integration/**/*.test.ts"],
  testPathIgnorePatterns: ["/node_modules/"],
};
