import { loadForPage } from "@/lib/api/server";

export function adminGetDashboardStats() {
  return loadForPage((api) => api.GET("/api/v1/admin/dashboard/stats"));
}
