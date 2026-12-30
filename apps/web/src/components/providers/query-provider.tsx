"use client";

import { MutationCache, QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { ApiError } from "@vilearnest/api-client";
import { useTranslations } from "next-intl";
import { useState } from "react";
import { toast } from "sonner";

import { errorMessage } from "@/lib/api/error-message";
import { HttpStatus } from "@/lib/constants/http";
import { queryStaleTimes } from "@/lib/query-stale-times";

const MAX_RETRIES = 3;

/** Asking again does not help when the API refused the request itself. */
function canRetry(failures: number, error: Error) {
  const isRefused =
    error instanceof ApiError &&
    error.status >= HttpStatus.BAD_REQUEST &&
    error.status < HttpStatus.INTERNAL_SERVER_ERROR;
  return !isRefused && failures < MAX_RETRIES;
}

/**
 * Handles every error in one place: a change that failed is a message, so that forms keep what was
 * typed, and data that could not be loaded shows the error page of the route.
 */
export function QueryProvider({ children }: { children: React.ReactNode }) {
  const t = useTranslations("errors");
  const [queryClient] = useState(
    () =>
      new QueryClient({
        defaultOptions: {
          queries: {
            staleTime: queryStaleTimes.default,
            refetchOnWindowFocus: false,
            retry: canRetry,
            throwOnError: (_error, query) => query.state.data === undefined,
          },
        },
        mutationCache: new MutationCache({
          onError: (error) => {
            toast.error(errorMessage(error, t));
          },
        }),
      }),
  );

  return <QueryClientProvider client={queryClient}>{children}</QueryClientProvider>;
}
