import { QueryClient } from "@tanstack/react-query";
import {
  adminCourseDetailQueryOptions,
  adminCourseStructureQueryOptions,
} from "@/features/courses/hooks/use-admin-course-queries";
import { adminGetCourse } from "@/features/courses/server";
import { hydrateQueryClient, prefetch, QueryHydrationBoundary } from "@/lib/query-hydration";
import { EditCourseClient } from "./_components/EditCourseClient";

type Params = Promise<{ courseId: string }>;

export default async function EditRoute({ params }: { params: Params }) {
  const { courseId } = await params;
  const queryClient = await hydrateQueryClient(new QueryClient(), [
    prefetch(adminCourseDetailQueryOptions(courseId, () => adminGetCourse(courseId))),
    prefetch(adminCourseStructureQueryOptions(courseId, () => adminGetCourse(courseId))),
  ]);

  return (
    <QueryHydrationBoundary queryClient={queryClient}>
      <EditCourseClient courseId={courseId} />
    </QueryHydrationBoundary>
  );
}
