import {
  dehydrate,
  type FetchQueryOptions,
  HydrationBoundary,
  type QueryClient,
  type QueryKey,
} from "@tanstack/react-query";
import type { ReactNode } from "react";

type Prefetch = (queryClient: QueryClient) => Promise<void>;

/** Wraps one query's options, so queries with different data types fit in one list. */
export function prefetch<TQueryFnData, TError, TData, TQueryKey extends QueryKey>(
  options: FetchQueryOptions<TQueryFnData, TError, TData, TQueryKey>,
): Prefetch {
  return (queryClient) => queryClient.prefetchQuery(options);
}

export async function hydrateQueryClient(queryClient: QueryClient, prefetches: Prefetch[]) {
  await Promise.all(prefetches.map((run) => run(queryClient)));
  return queryClient;
}

export function QueryHydrationBoundary({
  children,
  queryClient,
}: {
  children: ReactNode;
  queryClient: QueryClient;
}) {
  return <HydrationBoundary state={dehydrate(queryClient)}>{children}</HydrationBoundary>;
}
