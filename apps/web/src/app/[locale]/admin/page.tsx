import { QueryClient } from "@tanstack/react-query";
import { getLocale, getTranslations } from "next-intl/server";
import { adminGetDashboardStats } from "@/app/data/admin/admin-get-dashboard-stats";
import { adminGetEnrollmentStats } from "@/app/data/admin/admin-get-enrollment-stats";
import { buttonVariants } from "@/components/ui/button";
import {
  adminDashboardStatsQueryOptions,
  adminEnrollmentStatsQueryOptions,
  adminRecentCoursesQueryOptions,
} from "@/features/courses/hooks/use-admin-course-queries";
import { adminGetRecentCourses } from "@/features/courses/server";
import { Link } from "@/i18n/navigation";
import type { Locale } from "@/i18n/pathname";
import { hydrateQueryClient, prefetch, QueryHydrationBoundary } from "@/lib/query-hydration";
import { AdminEnrollmentChartSection } from "./_components/AdminEnrollmentChartSection";
import { AdminRecentCoursesSection } from "./_components/AdminRecentCoursesSection";
import { AdminSectionCards } from "./_components/AdminSectionCards";

export default async function AdminIndexPage() {
  const t = await getTranslations("admin");
  const locale = (await getLocale()) as Locale;
  const queryClient = await hydrateQueryClient(new QueryClient(), [
    prefetch(adminDashboardStatsQueryOptions(adminGetDashboardStats)),
    prefetch(adminEnrollmentStatsQueryOptions(adminGetEnrollmentStats)),
    prefetch(adminRecentCoursesQueryOptions(locale, () => adminGetRecentCourses(locale))),
  ]);

  return (
    <QueryHydrationBoundary queryClient={queryClient}>
      <AdminSectionCards />
      <AdminEnrollmentChartSection />
      <div className="space-y-4">
        <div className="flex items-center justify-between">
          <h2 className="text-xl font-semibold">{t("recentCourses")}</h2>
          <Link className={buttonVariants({ variant: "outline" })} href="/admin/courses">
            {t("viewAllCourses")}
          </Link>
        </div>
        <AdminRecentCoursesSection />
      </div>
    </QueryHydrationBoundary>
  );
}
