import { QueryClient } from "@tanstack/react-query";
import { ResetOnLeave } from "@/components/general/ResetOnLeave";
import {
  adminCourseDetailQueryOptions,
  adminCourseStructureQueryOptions,
  EditCourseClient,
} from "@/features/course-admin";
import { adminGetCourse } from "@/features/course-admin/server";
import { hydrateQueryClient, prefetch, QueryHydrationBoundary } from "@/lib/query-hydration";

type Params = Promise<{ courseId: string }>;

export default async function EditRoute({ params }: { params: Params }) {
  const { courseId } = await params;
  const queryClient = await hydrateQueryClient(new QueryClient(), [
    prefetch(adminCourseDetailQueryOptions(courseId, () => adminGetCourse(courseId))),
    prefetch(adminCourseStructureQueryOptions(courseId, () => adminGetCourse(courseId))),
  ]);

  return (
    <QueryHydrationBoundary queryClient={queryClient}>
      <ResetOnLeave>
        <EditCourseClient courseId={courseId} />
      </ResetOnLeave>
    </QueryHydrationBoundary>
  );
}
