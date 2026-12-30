import { createApiClient } from "@vilearnest/api-client";
import { env } from "@/lib/env";

/** Calls the API from the browser, as the visitor who is signed in there. */
export const browserApi = createApiClient({
  baseUrl: env.PUBLIC_API_URL,
  credentials: "include",
});
