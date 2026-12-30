import { QueryClient } from "@tanstack/react-query";
import { getLocale } from "next-intl/server";
import { availableCoursesQueryOptions } from "@/features/courses/hooks/use-dashboard-courses-query";
import type { Locale } from "@/i18n/pathname";
import { hydrateQueryClient, prefetch, QueryHydrationBoundary } from "@/lib/query-hydration";
import { getAllCourses } from "../api/get-all-courses";
import { getEnrolledCourses } from "../api/get-enrolled-courses";
import { withoutEnrolled } from "../lib/course-progress";
import { AvailableCoursesClientSection } from "./AvailableCoursesClientSection";

export async function AvailableCoursesSection() {
  const locale = (await getLocale()) as Locale;
  const queryClient = await hydrateQueryClient(new QueryClient(), [
    prefetch(
      availableCoursesQueryOptions(locale, async () => {
        const [courses, enrolledCourses] = await Promise.all([
          getAllCourses(locale),
          getEnrolledCourses(locale),
        ]);
        return withoutEnrolled(courses, enrolledCourses);
      }),
    ),
  ]);

  return (
    <QueryHydrationBoundary queryClient={queryClient}>
      <AvailableCoursesClientSection />
    </QueryHydrationBoundary>
  );
}
