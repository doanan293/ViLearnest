import type { QueryClient } from "@tanstack/react-query";
import { refreshCourseCache } from "../api/refresh-course-cache";
import { adminCourseDetailQueryOptions } from "../hooks/use-admin-course-queries";

/** Shows a saved change to visitors at once. */
export async function refreshPublicCourses(...slugs: string[]) {
  try {
    await refreshCourseCache([...new Set(slugs)]);
  } catch {
    // The change is saved, and visitors see it within five minutes anyway.
  }
}

/** The slug that visitors know a course by, before a change to it. */
export async function getCourseSlug(queryClient: QueryClient, courseId: string) {
  const course = await queryClient.ensureQueryData(adminCourseDetailQueryOptions(courseId));
  return course.slug;
}
