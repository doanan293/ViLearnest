import { type QueryClient, queryOptions, useQuery } from "@tanstack/react-query";
import type { UserProfile, UserSummary } from "@vilearnest/api-client";
import { browserApi } from "@/lib/api/browser";
import { queryKeys } from "@/lib/query-keys";

/** Every user, for admins. The server passes its own `queryFn`. */
export function adminUsersQueryOptions(
  queryFn: () => Promise<UserSummary[]> = () => browserApi.GET("/api/v1/admin/users"),
) {
  return queryOptions({ queryKey: queryKeys.admin.users.list(), queryFn });
}

/** Every user, for admins. */
export function useAdminUsersQuery() {
  return useQuery(adminUsersQueryOptions());
}

/** Shows a saved profile in the list of users without loading the list again. */
export function patchAdminUsersListProfile(
  queryClient: QueryClient,
  { profile, ...user }: UserProfile,
) {
  const saved: UserSummary = {
    ...user,
    phoneNumber: profile?.phoneNumber ?? null,
    phoneVerified: profile?.phoneVerified ?? false,
  };
  queryClient.setQueryData<UserSummary[]>(queryKeys.admin.users.list(), (users) =>
    users?.map((current) => (current.id === saved.id ? saved : current)),
  );
}
