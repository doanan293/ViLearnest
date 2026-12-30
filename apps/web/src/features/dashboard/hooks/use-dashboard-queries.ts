import { queryOptions } from "@tanstack/react-query";
import type { DashboardStats, EnrollmentDay } from "@vilearnest/api-client";
import { browserApi } from "@/lib/api/browser";
import { queryKeys } from "@/lib/query-keys";
import { queryStaleTimes } from "@/lib/query-stale-times";

type QueryFn<T> = () => Promise<T>;

/** The numbers of the admin dashboard. */
export function adminDashboardStatsQueryOptions(
  queryFn: QueryFn<DashboardStats> = () => browserApi.GET("/api/v1/admin/dashboard/stats"),
) {
  return queryOptions({
    queryKey: queryKeys.admin.dashboard.stats(),
    queryFn,
    staleTime: queryStaleTimes.dashboard,
  });
}

/** Enrollments per day. */
export function adminEnrollmentStatsQueryOptions(
  queryFn: QueryFn<EnrollmentDay[]> = () =>
    browserApi.GET("/api/v1/admin/dashboard/enrollment-stats"),
) {
  return queryOptions({
    queryKey: queryKeys.admin.dashboard.enrollmentStats(),
    queryFn,
    staleTime: queryStaleTimes.dashboard,
  });
}
