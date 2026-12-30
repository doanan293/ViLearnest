import { QueryClient } from "@tanstack/react-query";
import { ProfileSettingsClient, profileQueryOptions } from "@/features/users";
import { getProfile } from "@/features/users/server";
import { hydrateQueryClient, prefetch, QueryHydrationBoundary } from "@/lib/query-hydration";

export default async function ProfileSettingsPage() {
  const queryClient = await hydrateQueryClient(new QueryClient(), [
    prefetch(profileQueryOptions(getProfile)),
  ]);

  return (
    <QueryHydrationBoundary queryClient={queryClient}>
      <ProfileSettingsClient />
    </QueryHydrationBoundary>
  );
}
