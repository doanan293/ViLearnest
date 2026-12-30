import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useLocale } from "next-intl";
import type { Locale } from "@/i18n/pathname";
import { browserApi } from "@/lib/api/browser";
import { queryKeys } from "@/lib/query-keys";
import { markLessonCompleted, rollbackCoursePlayerProgress } from "./use-course-player-query";

/** Completes a lesson. The page shows it at once. */
export function useCompleteLessonMutation() {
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
