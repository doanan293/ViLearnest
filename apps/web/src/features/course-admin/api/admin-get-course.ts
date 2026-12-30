import { loadForPage } from "@/lib/api/server";

export function adminGetCourse(courseId: string) {
  return loadForPage((api) =>
    api.GET("/api/v1/admin/courses/{course_id}", { params: { path: { course_id: courseId } } }),
  );
}
