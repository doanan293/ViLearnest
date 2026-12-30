import {
  dehydrate,
  type FetchQueryOptions,
  HydrationBoundary,
  type QueryClient,
  type QueryKey,
} from "@tanstack/react-query";
import { io } from "next/cache";
import type { ReactNode } from "react";

type Prefetch = (queryClient: QueryClient) => Promise<void>;

/**
 * Wraps one query's options, so queries with different data types fit in one list. An error is
 * thrown, so that the page shows it.
 */
export function prefetch<TQueryFnData, TError, TData, TQueryKey extends QueryKey>(
  options: FetchQueryOptions<TQueryFnData, TError, TData, TQueryKey>,
): Prefetch {
  return async (queryClient) => {
    await queryClient.fetchQuery(options);
  };
}

/** Loads every query at once, for one visitor: never for a page prepared in advance. */
export async function hydrateQueryClient(queryClient: QueryClient, prefetches: Prefetch[]) {
  // A query remembers when it was loaded.
  await io();
  await Promise.all(prefetches.map((run) => run(queryClient)));
  return queryClient;
}

/** Hands what the server loaded to the queries in the browser. */
export function QueryHydrationBoundary({
  children,
  queryClient,
}: {
  children: ReactNode;
  queryClient: QueryClient;
}) {
  return <HydrationBoundary state={dehydrate(queryClient)}>{children}</HydrationBoundary>;
}
