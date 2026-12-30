import { queryOptions, useQuery } from "@tanstack/react-query";
import { ApiError, type Session } from "@vilearnest/api-client";
import { browserApi } from "@/lib/api/browser";
import { HttpStatus } from "@/lib/constants/http";
import { queryKeys } from "@/lib/query-keys";

async function getSession(): Promise<Session | null> {
  try {
    return await browserApi.GET("/api/v1/auth/session");
  } catch (error) {
    if (error instanceof ApiError && error.status === HttpStatus.UNAUTHORIZED) return null;
    throw error;
  }
}

/** Who is signed in: `null` for nobody. Every part of the page shares this one query. */
export function useSession() {
  return useQuery(
    queryOptions({
      queryKey: queryKeys.session(),
      queryFn: getSession,
      // Without an answer the page looks signed out; it must not become an error page.
      throwOnError: false,
    }),
  );
}
