import type { Locale } from "@/i18n/pathname";
import { loadForPage } from "@/lib/api/server";

export function getLessonContent(lessonId: string, locale: Locale) {
  return loadForPage((api) =>
    api.GET("/api/v1/lessons/{lesson_id}", {
      params: { path: { lesson_id: lessonId }, query: { locale } },
    }),
  );
}
