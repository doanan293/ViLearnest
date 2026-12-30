import { queryOptions, useQuery } from "@tanstack/react-query";
import type { UserProfile } from "@vilearnest/api-client";
import { browserApi } from "@/lib/api/browser";
import { queryKeys } from "@/lib/query-keys";
import { queryStaleTimes } from "@/lib/query-stale-times";

/** The profile of the signed-in user. The server passes its own `queryFn`. */
export function profileQueryOptions(
  queryFn: () => Promise<UserProfile> = () => browserApi.GET("/api/v1/profile/me"),
) {
  return queryOptions({
    queryKey: queryKeys.profile.me(),
    queryFn,
    staleTime: queryStaleTimes.profile,
  });
}

/** Any user's profile, for admins. The server passes its own `queryFn`. */
export function adminProfileQueryOptions(
  userId: string,
  queryFn: () => Promise<UserProfile> = () =>
    browserApi.GET("/api/v1/admin/users/{user_id}/profile", {
      params: { path: { user_id: userId } },
    }),
) {
  return queryOptions({
    queryKey: queryKeys.profile.adminUser(userId),
    queryFn,
    staleTime: queryStaleTimes.profile,
  });
}

/** The profile of the signed-in user. */
export function useProfileQuery() {
  return useQuery(profileQueryOptions());
}

/** Any user's profile, for admins. */
export function useAdminProfileQuery(userId: string) {
  return useQuery(adminProfileQueryOptions(userId));
}
