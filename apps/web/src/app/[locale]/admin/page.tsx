import { QueryClient } from "@tanstack/react-query";
import { getLocale, getTranslations } from "next-intl/server";
import { buttonVariants } from "@/components/ui/button";
import { adminRecentCoursesQueryOptions } from "@/features/course-admin";
import { adminGetRecentCourses } from "@/features/course-admin/server";
import {
  AdminEnrollmentChartSection,
  AdminRecentCoursesSection,
  AdminSectionCards,
  adminDashboardStatsQueryOptions,
  adminEnrollmentStatsQueryOptions,
} from "@/features/dashboard";
import { adminGetDashboardStats, adminGetEnrollmentStats } from "@/features/dashboard/server";
import { Link } from "@/i18n/navigation";
import type { Locale } from "@/i18n/pathname";
import { hydrateQueryClient, prefetch, QueryHydrationBoundary } from "@/lib/query-hydration";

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
