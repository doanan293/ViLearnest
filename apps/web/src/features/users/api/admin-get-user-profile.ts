import { loadForPage } from "@/lib/api/server";

export function adminGetUserProfile(userId: string) {
  return loadForPage((api) =>
    api.GET("/api/v1/admin/users/{user_id}/profile", { params: { path: { user_id: userId } } }),
  );
}
