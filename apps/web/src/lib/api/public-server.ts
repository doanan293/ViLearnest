import "server-only";
import { createApiClient } from "@vilearnest/api-client";
import { serverApiUrl } from "./server-url";

/** Reads what everybody may see. It never reads cookies or headers of the request. */
export const publicApi = createApiClient({
  baseUrl: serverApiUrl,
  fetch: (request) => fetch(request, { cache: "no-store" }),
});
