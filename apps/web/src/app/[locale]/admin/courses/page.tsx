import { QueryClient } from "@tanstack/react-query";
import { getLocale, getTranslations } from "next-intl/server";
import { buttonVariants } from "@/components/ui/button";
import { adminCourseListQueryOptions } from "@/features/courses/hooks/use-admin-course-queries";
import { adminGetCourses } from "@/features/courses/server";
import { Link } from "@/i18n/navigation";
import type { Locale } from "@/i18n/pathname";
import { hydrateQueryClient, prefetch, QueryHydrationBoundary } from "@/lib/query-hydration";
import { AdminCoursesClientSection } from "./_components/AdminCoursesClientSection";

export default async function AdminCoursesPage() {
  const locale = (await getLocale()) as Locale;
  const [t, queryClient] = await Promise.all([
    getTranslations("admin"),
    hydrateQueryClient(new QueryClient(), [
      prefetch(adminCourseListQueryOptions(locale, () => adminGetCourses(locale))),
    ]),
  ]);

  return (
    <div className="flex flex-col gap-6 p-6">
      <div className="flex flex-col gap-4 sm:flex-row sm:items-center sm:justify-between">
        <h1 className="text-3xl font-bold tracking-tight">{t("courseDashboard")}</h1>
        <Link className={buttonVariants()} href="/admin/courses/create">
          {t("createNewCourse")}
        </Link>
      </div>
      <QueryHydrationBoundary queryClient={queryClient}>
        <AdminCoursesClientSection />
      </QueryHydrationBoundary>
    </div>
  );
}
