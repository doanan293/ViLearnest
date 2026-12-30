"use client";

import { useQueryClient } from "@tanstack/react-query";
import { useCallback } from "react";
import { adminCourseDetailQueryOptions } from "./use-admin-course-queries";

/** Loads a course for editing once the admin points at it. */
export function useAdminCourseIntentPrefetch(courseId: string) {
  const queryClient = useQueryClient();
  return useCallback(
    () => queryClient.prefetchQuery(adminCourseDetailQueryOptions(courseId)),
    [courseId, queryClient],
  );
}
