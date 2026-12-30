import type { Locale } from "@/i18n/pathname";
import { loadForPage } from "@/lib/api/server";

export function adminGetRecentCourses(locale: Locale) {
  return loadForPage((api) =>
    api.GET("/api/v1/admin/courses/recent", { params: { query: { locale } } }),
  );
}
