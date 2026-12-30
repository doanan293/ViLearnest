import { type QueryClient, useMutation, useQueryClient } from "@tanstack/react-query";
import { useLocale } from "next-intl";
import type { Locale } from "@/i18n/pathname";
import { browserApi } from "@/lib/api/browser";
import { queryKeys } from "@/lib/query-keys";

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
