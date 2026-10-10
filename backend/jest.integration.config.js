import baseConfig from "./jest.config.js";

export default {
  ...baseConfig,
  setupFiles: ["<rootDir>/tests/jest.integration.setup.ts"],
  testMatch: ["<rootDir>/tests/integration/**/*.test.ts"],
  testPathIgnorePatterns: [],
};
