import { QueryClient } from "@tanstack/react-query";
import type { ReactNode } from "react";
import { CourseSidebar, courseSidebarQueryOptions } from "@/features/learning";
import { getCourseSidebarData } from "@/features/learning/server";
import type { Locale } from "@/i18n/pathname";
import { QueryHydrationBoundary } from "@/lib/query-hydration";

interface iAppProps {
  params: Promise<{ slug: string; locale: string }>;
  children: ReactNode;
}

export default async function CourseLayout({ children, params }: iAppProps) {
  const { slug, locale } = await params;

  //server-side security check and lightweight data fetching
  const queryClient = new QueryClient();
  await queryClient.fetchQuery(
    courseSidebarQueryOptions(slug, locale as Locale, () =>
      getCourseSidebarData(slug, locale as Locale),
    ),
  );

  return (
    <QueryHydrationBoundary queryClient={queryClient}>
      {/* Side by side when both fit; otherwise the lesson comes first and the outline below it. */}
      <div className="flex flex-1 flex-col-reverse gap-8 @3xl/main:flex-row @3xl/main:gap-6">
        <div className="shrink-0 border-border @3xl/main:w-80 @3xl/main:border-r @3xl/main:pr-4">
          <CourseSidebar slug={slug} />
        </div>
        <div className="flex-1 overflow-hidden">{children}</div>
      </div>
    </QueryHydrationBoundary>
  );
}
