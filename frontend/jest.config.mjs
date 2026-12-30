/** @type {import("jest").Config} */
const config = {
  testEnvironment: "jsdom",
  roots: ["<rootDir>/tests"],
  testPathIgnorePatterns: ["<rootDir>/tests/e2e/"],
  testMatch: ["**/*.{spec,test}.{ts,tsx}"],
  moduleNameMapper: {
    "^@/(.*)$": "<rootDir>/src/$1",
  },
  transform: {
    "^.+\\.[jt]sx?$": [
      "@swc/jest",
      {
        jsc: {
          parser: { syntax: "typescript", tsx: true },
          transform: { react: { runtime: "automatic" } },
          target: "es2024",
        },
        module: { type: "commonjs" },
      },
    ],
  },
  // html-react-parser's own dependencies ship only ES modules, which Jest must compile.
  transformIgnorePatterns: [
    "/node_modules/(?!(?:.*/)?(?:dom-serializer|domelementtype|domhandler|domutils|entities|html-dom-parser|htmlparser2)/)",
  ],
  setupFilesAfterEnv: ["<rootDir>/src/test-utils/setup.ts"],
  collectCoverageFrom: [
    "**/*.{ts,tsx}",
    "!**/*.d.ts",
    "!src/app/**/*",
    "!src/test-utils/**",
    "!next-env.d.ts",
  ],
};

export default config;
