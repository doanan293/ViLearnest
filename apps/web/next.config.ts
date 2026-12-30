import { readdirSync } from "node:fs";
import type { NextConfig } from "next";
import createNextIntlPlugin from "next-intl/plugin";

const withNextIntl = createNextIntlPlugin("./src/i18n/request.ts");

const nextConfig: NextConfig = {
  env: {
    PUBLIC_API_URL: process.env.PUBLIC_API_URL || "http://localhost:5000",
  },
  // The API client is TypeScript source.
  transpilePackages: ["@vilearnest/api-client"],
  cacheComponents: true,
  // `next dev` would write an `AGENTS.md` here. The repository has one, in the root.
  agentRules: false,
  experimental: {
    agentUpgrade: false,
    // A page loads only what it takes from a feature, not everything that the feature offers.
    optimizePackageImports: readdirSync("src/features").map((name) => `@/features/${name}`),
  },
  images: {
    remotePatterns: [{ hostname: "andv-lms.t3.storage.dev", port: "", protocol: "https" }],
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
