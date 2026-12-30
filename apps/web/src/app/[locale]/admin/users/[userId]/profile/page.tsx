import { QueryClient } from "@tanstack/react-query";
import { ResetOnLeave } from "@/components/general/ResetOnLeave";
import { AdminProfileSettingsClient, adminProfileQueryOptions } from "@/features/users";
import { adminGetUserProfile } from "@/features/users/server";
import { hydrateQueryClient, prefetch, QueryHydrationBoundary } from "@/lib/query-hydration";

type Params = Promise<{
  userId: string;
}>;

export default async function AdminUserProfilePage({ params }: { params: Params }) {
  const { userId } = await params;
  const queryClient = await hydrateQueryClient(new QueryClient(), [
    prefetch(adminProfileQueryOptions(userId, () => adminGetUserProfile(userId))),
  ]);

  return (
    <QueryHydrationBoundary queryClient={queryClient}>
      <ResetOnLeave>
        <AdminProfileSettingsClient userId={userId} />
      </ResetOnLeave>
    </QueryHydrationBoundary>
  );
}
