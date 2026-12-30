import { loadForPage } from "@/lib/api/server";

export function adminGetEnrollmentStats() {
  return loadForPage((api) => api.GET("/api/v1/admin/dashboard/enrollment-stats"));
}
