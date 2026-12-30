import type { Locale } from "@/i18n/pathname";
import { loadForPage } from "@/lib/api/server";

export function getEnrolledCourses(locale: Locale) {
  return loadForPage((api) => api.GET("/api/v1/enrollments", { params: { query: { locale } } }));
}
