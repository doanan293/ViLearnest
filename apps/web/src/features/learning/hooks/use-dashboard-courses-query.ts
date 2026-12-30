import { queryOptions, useQuery } from "@tanstack/react-query";
import type { CourseSummary, EnrolledCourse } from "@vilearnest/api-client";
import { useLocale } from "next-intl";
import type { Locale } from "@/i18n/pathname";
import { browserApi } from "@/lib/api/browser";
import { queryKeys } from "@/lib/query-keys";
import { queryStaleTimes } from "@/lib/query-stale-times";
import { withoutEnrolled } from "../lib/course-progress";

type QueryFn<T> = () => Promise<T>;

const getEnrolledCourses = (locale: Locale) =>
  browserApi.GET("/api/v1/enrollments", { params: { query: { locale } } });

async function getAvailableCourses(locale: Locale) {
  const [courses, enrolled] = await Promise.all([
    browserApi.GET("/api/v1/courses", { params: { query: { locale } } }),
    getEnrolledCourses(locale),
  ]);
  return withoutEnrolled(courses, enrolled);
}

/** The learner's courses with their progress. */
export function enrolledCoursesQueryOptions(
  locale: Locale,
  queryFn: QueryFn<EnrolledCourse[]> = () => getEnrolledCourses(locale),
) {
  return queryOptions({
    queryKey: queryKeys.dashboard.enrolledCourses(locale),
    queryFn,
    staleTime: queryStaleTimes.dashboard,
  });
}

/** The courses that the learner can still enroll in. */
export function availableCoursesQueryOptions(
  locale: Locale,
  queryFn: QueryFn<CourseSummary[]> = () => getAvailableCourses(locale),
) {
  return queryOptions({
    queryKey: queryKeys.dashboard.availableCourses(locale),
    queryFn,
    staleTime: queryStaleTimes.catalog,
  });
}

/** The learner's courses, in the language of the page. */
export function useEnrolledCoursesQuery() {
  const locale = useLocale() as Locale;
  return useQuery(enrolledCoursesQueryOptions(locale));
}

/** The courses that the learner can still enroll in, in the language of the page. */
export function useAvailableCoursesQuery() {
  const locale = useLocale() as Locale;
  return useQuery(availableCoursesQueryOptions(locale));
}
