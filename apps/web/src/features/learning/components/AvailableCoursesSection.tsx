import { QueryClient } from "@tanstack/react-query";
import { getLocale } from "next-intl/server";
import { getPublishedCourses } from "@/features/courses/server";
import type { Locale } from "@/i18n/pathname";
import { hydrateQueryClient, prefetch, QueryHydrationBoundary } from "@/lib/query-hydration";
import { getEnrolledCourses } from "../api/get-enrolled-courses";
import { availableCoursesQueryOptions } from "../hooks/use-dashboard-courses-query";
import { withoutEnrolled } from "../lib/course-progress";
import { AvailableCoursesClientSection } from "./AvailableCoursesClientSection";

export async function AvailableCoursesSection() {
  const locale = (await getLocale()) as Locale;
  const queryClient = await hydrateQueryClient(new QueryClient(), [
    prefetch(
      availableCoursesQueryOptions(locale, async () => {
        const [courses, enrolledCourses] = await Promise.all([
          getPublishedCourses(locale),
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
