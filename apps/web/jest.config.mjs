// `src/lib/env.ts` refuses to load without these.
process.env.PUBLIC_API_URL = "http://api.test";
process.env.NEXT_PUBLIC_STORAGE_URL = "https://files.test/bucket";

/** @type {import("jest").Config} */
const config = {
  testEnvironment: "jsdom",
  // Typing into a whole form takes seconds while the other checks use the processor too.
  testTimeout: 30_000,
  roots: ["<rootDir>/tests"],
  testPathIgnorePatterns: ["<rootDir>/tests/e2e/"],
  testMatch: ["**/*.{spec,test}.{ts,tsx}"],
  moduleNameMapper: {
    // Next.js replaces this package, which only guards bundles.
    "^server-only$": "next/dist/compiled/server-only/empty.js",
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
  // These and the packages they need ship only ES modules, which Jest must compile.
  transformIgnorePatterns: [
    "/node_modules/(?!(?:.*/)?(?:@t3-oss|@formatjs|icu-minify|intl-messageformat|next-intl|use-intl|openapi-fetch|openapi-typescript-helpers|dom-serializer|domelementtype|domhandler|domutils|entities|html-dom-parser|htmlparser2)/)",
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
