import { type QueryClient, queryOptions, useQuery } from "@tanstack/react-query";
import { ApiError, type LearnerCourse, type LessonPage } from "@vilearnest/api-client";
import { useLocale } from "next-intl";
import type { Locale } from "@/i18n/pathname";
import { browserApi } from "@/lib/api/browser";
import { HttpStatus } from "@/lib/constants/http";
import { queryKeys } from "@/lib/query-keys";
import { queryStaleTimes } from "@/lib/query-stale-times";
import { completeLesson } from "../lib/course-progress";

type QueryFn<T> = () => Promise<T>;

type Place = { slug: string; lessonId: string; locale: Locale };
type ProgressSnapshot = {
  sidebar: LearnerCourse | undefined;
  lesson: LessonPage | undefined;
};

/** The course that somebody is learning, with their progress. */
export function courseSidebarQueryOptions(
  slug: string,
  locale: Locale,
  queryFn: QueryFn<LearnerCourse> = () =>
    browserApi.GET("/api/v1/courses/by-slug/{slug}/sidebar", {
      params: { path: { slug }, query: { locale } },
    }),
) {
  return queryOptions({
    queryKey: queryKeys.dashboard.courseSidebar(slug, locale),
    queryFn,
    staleTime: queryStaleTimes.coursePlayer,
  });
}

/** One lesson with its video and text. */
export function lessonContentQueryOptions(
  lessonId: string,
  locale: Locale,
  queryFn: QueryFn<LessonPage> = () =>
    browserApi.GET("/api/v1/lessons/{lesson_id}", {
      params: { path: { lesson_id: lessonId }, query: { locale } },
    }),
) {
  return queryOptions({
    queryKey: queryKeys.dashboard.lessonContent(lessonId, locale),
    queryFn,
    staleTime: queryStaleTimes.coursePlayer,
  });
}

/** The course that somebody is learning, in the language of the page. */
export function useCourseSidebarQuery(slug: string) {
  const locale = useLocale() as Locale;
  return useQuery(courseSidebarQueryOptions(slug, locale));
}

/** One lesson, in the language of the page. */
export function useLessonContentQuery(lessonId: string) {
  const locale = useLocale() as Locale;
  return useQuery(lessonContentQueryOptions(lessonId, locale));
}

async function isEnrolled(courseId: string) {
  try {
    const { enrolled } = await browserApi.GET("/api/v1/enrollments/courses/{course_id}", {
      params: { path: { course_id: courseId } },
    });
    return enrolled;
  } catch (error) {
    // Signed-out visitors are simply not enrolled.
    if (error instanceof ApiError && error.status === HttpStatus.UNAUTHORIZED) return false;
    throw error;
  }
}

/** Whether the visitor is enrolled. The button that needs it handles the error itself. */
export function enrollmentStatusQueryOptions(courseId: string) {
  return queryOptions({
    queryKey: queryKeys.courses.enrollmentStatus(courseId),
    queryFn: () => isEnrolled(courseId),
    staleTime: queryStaleTimes.enrollment,
    throwOnError: false,
  });
}

/** Whether the visitor is enrolled in a course. */
export function useEnrollmentStatusQuery(courseId: string) {
  return useQuery(enrollmentStatusQueryOptions(courseId));
}

/** Shows a lesson as completed, on its own page and in the course's sidebar. */
export function markLessonCompleted(
  queryClient: QueryClient,
  { slug, lessonId, locale }: Place,
): ProgressSnapshot {
  const sidebarKey = queryKeys.dashboard.courseSidebar(slug, locale);
  const lessonKey = queryKeys.dashboard.lessonContent(lessonId, locale);
  const snapshot = {
    sidebar: queryClient.getQueryData<LearnerCourse>(sidebarKey),
    lesson: queryClient.getQueryData<LessonPage>(lessonKey),
  };
  queryClient.setQueryData<LearnerCourse>(
    sidebarKey,
    (course) => course && completeLesson(course, lessonId),
  );
  queryClient.setQueryData<LessonPage>(
    lessonKey,
    (lesson) => lesson && { ...lesson, completed: true },
  );
  return snapshot;
}

/** Shows the progress as it was before a change that failed. */
export function rollbackCoursePlayerProgress(
  queryClient: QueryClient,
  { slug, lessonId, locale }: Place,
  snapshot: ProgressSnapshot,
) {
  queryClient.setQueryData(queryKeys.dashboard.courseSidebar(slug, locale), snapshot.sidebar);
  queryClient.setQueryData(queryKeys.dashboard.lessonContent(lessonId, locale), snapshot.lesson);
}
