import { queryOptions, useQueryClient } from "@tanstack/react-query";
import type { AdminCourse, AdminCourseSummary, AdminLesson } from "@vilearnest/api-client";
import { useCallback } from "react";
import type { Locale } from "@/i18n/pathname";
import { browserApi } from "@/lib/api/browser";
import { queryKeys } from "@/lib/query-keys";
import { queryStaleTimes } from "@/lib/query-stale-times";

// The browser asks the API itself. A page that loads the data on the server passes its own
// `queryFn`, and the browser finds the answer in the cache.
type QueryFn<T> = () => Promise<T>;

const inLocale = (locale: Locale) => ({ params: { query: { locale } } });
const ofCourse = (courseId: string) => ({ params: { path: { course_id: courseId } } });

/** Every course, titled in one language. */
export function adminCourseListQueryOptions(
  locale: Locale,
  queryFn: QueryFn<AdminCourseSummary[]> = () =>
    browserApi.GET("/api/v1/admin/courses", inLocale(locale)),
) {
  return queryOptions({
    queryKey: queryKeys.admin.courses.list(locale),
    queryFn,
    staleTime: queryStaleTimes.adminList,
  });
}

/** The newest courses, titled in one language. */
export function adminRecentCoursesQueryOptions(
  locale: Locale,
  queryFn: QueryFn<AdminCourseSummary[]> = () =>
    browserApi.GET("/api/v1/admin/courses/recent", inLocale(locale)),
) {
  return queryOptions({
    queryKey: queryKeys.admin.courses.recent(locale),
    queryFn,
    staleTime: queryStaleTimes.adminList,
  });
}

/** A course with both languages, for its form. */
export function adminCourseDetailQueryOptions(
  courseId: string,
  queryFn: QueryFn<AdminCourse> = () =>
    browserApi.GET("/api/v1/admin/courses/{course_id}", ofCourse(courseId)),
) {
  return queryOptions({
    queryKey: queryKeys.admin.courses.detail(courseId),
    queryFn,
    staleTime: queryStaleTimes.adminEdit,
  });
}

/** The same course for its chapters and lessons, which change on their own. */
export function adminCourseStructureQueryOptions(
  courseId: string,
  queryFn: QueryFn<AdminCourse> = () =>
    browserApi.GET("/api/v1/admin/courses/{course_id}", ofCourse(courseId)),
) {
  return queryOptions({
    queryKey: queryKeys.admin.courseStructure(courseId),
    queryFn,
    staleTime: queryStaleTimes.adminEdit,
  });
}

/** A lesson with both languages. */
export function adminLessonQueryOptions(
  lessonId: string,
  queryFn: QueryFn<AdminLesson> = () =>
    browserApi.GET("/api/v1/admin/lessons/{lesson_id}", {
      params: { path: { lesson_id: lessonId } },
    }),
) {
  return queryOptions({
    queryKey: queryKeys.admin.lesson(lessonId),
    queryFn,
    staleTime: queryStaleTimes.adminEdit,
  });
}

/** Loads a course for editing once the admin points at it. */
export function useAdminCourseIntentPrefetch(courseId: string) {
  const queryClient = useQueryClient();
  return useCallback(
    () => queryClient.prefetchQuery(adminCourseDetailQueryOptions(courseId)),
    [courseId, queryClient],
  );
}
