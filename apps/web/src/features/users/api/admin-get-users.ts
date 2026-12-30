import { loadForPage } from "@/lib/api/server";

export function adminGetUsers() {
  return loadForPage((api) => api.GET("/api/v1/admin/users"));
}
