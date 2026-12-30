import { useMutation, useQueryClient } from "@tanstack/react-query";
import type { ProfileBody, UserProfile } from "@vilearnest/api-client";
import { browserApi } from "@/lib/api/browser";
import { queryKeys } from "@/lib/query-keys";
import { patchAdminUsersListProfile } from "./use-admin-users-query";

function saveProfile(body: ProfileBody, userId: string | undefined): Promise<UserProfile> {
  if (!userId) return browserApi.PUT("/api/v1/profile/me", { body });
  return browserApi.PUT("/api/v1/admin/users/{user_id}/profile", {
    params: { path: { user_id: userId } },
    body,
  });
}

/** Saves the signed-in user's profile, or with a `userId` somebody else's, as an admin. */
export function useUpdateProfileMutation(userId?: string) {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (body: ProfileBody) => saveProfile(body, userId),
    onSuccess: (saved) => {
      const key = userId ? queryKeys.profile.adminUser(userId) : queryKeys.profile.me();
      queryClient.setQueryData<UserProfile>(key, saved);
      patchAdminUsersListProfile(queryClient, saved);
      // The session holds the name and picture that the menu shows.
      void queryClient.invalidateQueries({ queryKey: queryKeys.session() });
    },
  });
}
