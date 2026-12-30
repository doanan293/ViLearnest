import "server-only";
import { env } from "@/lib/env";

/** Where this server reaches the API. Browsers use `PUBLIC_API_URL`. */
export const serverApiUrl = env.INTERNAL_API_URL ?? env.PUBLIC_API_URL;
