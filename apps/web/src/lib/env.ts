import { createEnv } from "@t3-oss/env-nextjs";
import { z } from "zod";

/** The API knows the same value while `APP_ENV` is `development`. */
const DEVELOPMENT_PROXY_SECRET = "mock-proxy-secret";
const isProduction = process.env.NODE_ENV === "production";
const secret = z.string().min(1);
/** The bucket of the storage in `docker-compose.yml`. */
const DEVELOPMENT_STORAGE = "http://localhost:9000/mock-bucket";
const storageUrl = z.url().transform((address) => address.replace(/\/+$/, ""));

export const env = createEnv({
  server: {
    INTERNAL_API_URL: isProduction ? z.url() : z.url().optional(),
    PROXY_SHARED_SECRET: isProduction ? secret : secret.default(DEVELOPMENT_PROXY_SECRET),
  },
  client: {
    NEXT_PUBLIC_STORAGE_URL: isProduction ? storageUrl : storageUrl.default(DEVELOPMENT_STORAGE),
  },
  // `next.config.ts` puts it into the browser's code.
  shared: {
    PUBLIC_API_URL: isProduction ? z.url() : z.url().default("http://localhost:5000"),
  },
  experimental__runtimeEnv: {
    NEXT_PUBLIC_STORAGE_URL: process.env.NEXT_PUBLIC_STORAGE_URL,
    PUBLIC_API_URL: process.env.PUBLIC_API_URL,
  },
  emptyStringAsUndefined: true,
});
