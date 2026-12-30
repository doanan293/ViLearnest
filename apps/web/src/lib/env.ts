import { createEnv } from "@t3-oss/env-nextjs";
import { z } from "zod";

/** The API knows the same value while `APP_ENV` is `development`. */
const DEVELOPMENT_PROXY_SECRET = "mock-proxy-secret";
const isProduction = process.env.NODE_ENV === "production";
const secret = z.string().min(1);

export const env = createEnv({
  server: {
    INTERNAL_API_URL: z.url().optional(),
    PROXY_SHARED_SECRET: isProduction ? secret : secret.default(DEVELOPMENT_PROXY_SECRET),
  },
  client: {
    NEXT_PUBLIC_S3_BUCKET_NAME_IMAGES: z.string().min(1),
  },
  // `next.config.ts` puts it into the browser's code.
  shared: {
    PUBLIC_API_URL: z.url().default("http://localhost:5000"),
  },
  experimental__runtimeEnv: {
    NEXT_PUBLIC_S3_BUCKET_NAME_IMAGES: process.env.NEXT_PUBLIC_S3_BUCKET_NAME_IMAGES,
    PUBLIC_API_URL: process.env.PUBLIC_API_URL,
  },
  emptyStringAsUndefined: true,
});
