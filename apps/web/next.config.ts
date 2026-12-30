import { readdirSync } from "node:fs";
import type { NextConfig } from "next";
import createNextIntlPlugin from "next-intl/plugin";

const withNextIntl = createNextIntlPlugin("./src/i18n/request.ts");

const storage = new URL(process.env.NEXT_PUBLIC_STORAGE_URL || "http://localhost:9000/mock-bucket");

const nextConfig: NextConfig = {
  // Without a value `env.ts` decides: a default for local work, an error in production.
  env: process.env.PUBLIC_API_URL ? { PUBLIC_API_URL: process.env.PUBLIC_API_URL } : {},
  // The API client is TypeScript source.
  transpilePackages: ["@vilearnest/api-client"],
  cacheComponents: true,
  partialPrefetching: true,
  // `next dev` would write an `AGENTS.md` here. The repository has one, in the root.
  agentRules: false,
  experimental: {
    agentUpgrade: false,
    // Lets the browser tests see what a click shows before the server answers.
    exposeTestingApiInProductionBuild: process.env.EXPOSE_TESTING_API === "1",
    // A page loads only what it takes from a feature, not everything that the feature offers.
    optimizePackageImports: readdirSync("src/features").map((name) => `@/features/${name}`),
  },
  images: {
    remotePatterns: [new URL(`${storage.href.replace(/\/$/, "")}/**`)],
    // Next.js refuses pictures from this computer, which is where the local storage is.
    dangerouslyAllowLocalIP: storage.hostname === "localhost",
  },
  webpack: (config) => {
    config.resolve.extensionAlias = {
      ".js": [".ts", ".tsx", ".js"],
    };
    return config;
  },
  turbopack: {},
};

export default withNextIntl(nextConfig);
