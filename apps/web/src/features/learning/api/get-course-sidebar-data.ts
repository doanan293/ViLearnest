import type { Locale } from "@/i18n/pathname";
import { loadForPage } from "@/lib/api/server";

export function getCourseSidebarData(slug: string, locale: Locale) {
  return loadForPage((api) =>
    api.GET("/api/v1/courses/by-slug/{slug}/sidebar", {
      params: { path: { slug }, query: { locale } },
    }),
  );
}
