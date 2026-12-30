import { queryOptions, useQuery, useQueryClient } from "@tanstack/react-query";
import { ApiError } from "@vilearnest/api-client";
import { useCallback } from "react";
import { browserApi } from "@/lib/api/browser";
import { HttpStatus } from "@/lib/constants/http";
import { queryKeys } from "@/lib/query-keys";
import { queryStaleTimes } from "@/lib/query-stale-times";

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

/** Loads the enrollment status once the visitor points at a course. */
export function useEnrollmentStatusIntentPrefetch(courseId: string) {
  const queryClient = useQueryClient();
  return useCallback(
    () => queryClient.prefetchQuery(enrollmentStatusQueryOptions(courseId)),
    [courseId, queryClient],
  );
}
