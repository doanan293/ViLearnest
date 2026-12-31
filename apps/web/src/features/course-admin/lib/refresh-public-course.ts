import type { QueryClient } from "@tanstack/react-query";
import { refreshCourseCache } from "../api/refresh-course-cache";
import { adminCourseDetailQueryOptions } from "../hooks/use-admin-course-queries";

/** Shows a saved change to visitors at once. An unknown slug still renews the lists. */
export async function refreshPublicCourses(...slugs: (string | undefined)[]) {
  try {
    await refreshCourseCache([...new Set(slugs.filter((slug) => slug !== undefined))]);
  } catch {
    // The change is saved, and visitors see it within five minutes anyway.
  }
}

/**
 * The slug that visitors know a course by, before a change to it. It is undefined when the course
 * cannot be loaded: that must not decide whether a change is saved.
 */
export async function getCourseSlug(queryClient: QueryClient, courseId: string) {
  try {
    const course = await queryClient.ensureQueryData(adminCourseDetailQueryOptions(courseId));
    return course.slug;
  } catch {
    return undefined;
  }
}
