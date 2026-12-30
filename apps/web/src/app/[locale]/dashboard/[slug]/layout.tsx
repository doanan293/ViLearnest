import { QueryClient } from "@tanstack/react-query";
import type { ReactNode } from "react";
import { CourseSidebar } from "@/features/courses";
import { courseSidebarQueryOptions } from "@/features/courses/hooks/use-course-player-query";
import { getCourseSidebarData } from "@/features/courses/server";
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
      <div className="flex flex-1">
        {/* sidebar - 30% */}
        <div className="w-80 border-r border-border shrink-0">
          <CourseSidebar slug={slug} />
        </div>
        {/* main content - 70% */}
        <div className="flex-1 overflow-hidden">{children}</div>
      </div>
    </QueryHydrationBoundary>
  );
}
