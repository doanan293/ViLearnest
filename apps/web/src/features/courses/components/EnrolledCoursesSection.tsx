import { QueryClient } from "@tanstack/react-query";
import { getLocale } from "next-intl/server";
import { enrolledCoursesQueryOptions } from "@/features/courses/hooks/use-dashboard-courses-query";
import type { Locale } from "@/i18n/pathname";
import { hydrateQueryClient, prefetch, QueryHydrationBoundary } from "@/lib/query-hydration";
import { getEnrolledCourses } from "../api/get-enrolled-courses";
import { EnrolledCoursesClientSection } from "./EnrolledCoursesClientSection";

export async function EnrolledCoursesSection() {
  const locale = (await getLocale()) as Locale;
  const queryClient = await hydrateQueryClient(new QueryClient(), [
    prefetch(enrolledCoursesQueryOptions(locale, () => getEnrolledCourses(locale))),
  ]);

  return (
    <QueryHydrationBoundary queryClient={queryClient}>
      <EnrolledCoursesClientSection />
    </QueryHydrationBoundary>
  );
}
