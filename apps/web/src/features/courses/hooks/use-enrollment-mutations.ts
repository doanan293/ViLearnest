import { type QueryClient, useMutation, useQueryClient } from "@tanstack/react-query";
import { useLocale } from "next-intl";
import type { Locale } from "@/i18n/pathname";
import { browserApi } from "@/lib/api/browser";
import { queryKeys } from "@/lib/query-keys";
import { markLessonCompleted, rollbackCoursePlayerProgress } from "./use-course-player-query";

// Keys without a locale match both languages, so both are asked again after a write.
function refreshCourseLists(queryClient: QueryClient) {
  void queryClient.invalidateQueries({ queryKey: queryKeys.dashboard.enrolledCourses() });
  void queryClient.invalidateQueries({ queryKey: queryKeys.dashboard.availableCourses() });
}

/** Gives access after a payment, without waiting for Stripe's own message to the API. */
export function useConfirmCheckoutMutation() {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (sessionId: string) =>
      browserApi.POST("/api/v1/enrollments/confirm", { body: { sessionId } }),
    onSuccess: () => refreshCourseLists(queryClient),
  });
}

/** Enrolls in a course. A paid one answers with the address of the payment page. */
export function useEnrollCourseMutation() {
  const queryClient = useQueryClient();
  const locale = useLocale() as Locale;

  return useMutation({
    mutationFn: (courseId: string) =>
      browserApi.POST("/api/v1/enrollments", { body: { courseId, locale } }),
    onSuccess: (enrollment, courseId) => {
      const queryKey = queryKeys.courses.enrollmentStatus(courseId);
      if (enrollment.status === "active") queryClient.setQueryData(queryKey, true);
      void queryClient.invalidateQueries({ queryKey });
      refreshCourseLists(queryClient);
    },
  });
}

/** Completes a lesson. The page shows it at once. */
export function useMarkLessonCompleteMutation() {
  const queryClient = useQueryClient();
  const locale = useLocale() as Locale;

  return useMutation({
    mutationFn: ({ lessonId }: { lessonId: string; slug: string }) =>
      browserApi.PUT("/api/v1/lessons/{lesson_id}/completion", {
        params: { path: { lesson_id: lessonId } },
      }),
    onMutate: async ({ lessonId, slug }) => {
      const { courseSidebar, lessonContent } = queryKeys.dashboard;
      await Promise.all([
        queryClient.cancelQueries({ queryKey: courseSidebar(slug, locale) }),
        queryClient.cancelQueries({ queryKey: lessonContent(lessonId, locale) }),
      ]);
      return markLessonCompleted(queryClient, { lessonId, slug, locale });
    },
    onError: (_error, { lessonId, slug }, snapshot) => {
      if (snapshot) {
        rollbackCoursePlayerProgress(queryClient, { slug, lessonId, locale }, snapshot);
      }
    },
    onSettled: (_result, _error, { lessonId, slug }) => {
      void queryClient.invalidateQueries({ queryKey: queryKeys.dashboard.courseSidebar(slug) });
      void queryClient.invalidateQueries({ queryKey: queryKeys.dashboard.lessonContent(lessonId) });
      void queryClient.invalidateQueries({ queryKey: queryKeys.dashboard.enrolledCourses() });
    },
  });
}
