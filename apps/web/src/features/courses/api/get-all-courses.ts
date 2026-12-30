import type { Locale } from "@/i18n/pathname";
import { publicApi } from "@/lib/api/public-server";

export function getAllCourses(locale: Locale) {
  return publicApi.GET("/api/v1/courses", { params: { query: { locale } } });
}
