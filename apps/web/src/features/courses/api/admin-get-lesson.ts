import { loadForPage } from "@/lib/api/server";

export function adminGetLesson(lessonId: string) {
  return loadForPage((api) =>
    api.GET("/api/v1/admin/lessons/{lesson_id}", { params: { path: { lesson_id: lessonId } } }),
  );
}
