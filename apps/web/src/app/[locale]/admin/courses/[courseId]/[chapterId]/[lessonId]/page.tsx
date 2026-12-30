import { QueryClient } from "@tanstack/react-query";
import { ResetOnLeave } from "@/components/general/ResetOnLeave";
import { adminLessonQueryOptions, LessonForm } from "@/features/course-admin";
import { adminGetLesson } from "@/features/course-admin/server";
import { QueryHydrationBoundary } from "@/lib/query-hydration";

type Params = Promise<{
  courseId: string;
  chapterId: string;
  lessonId: string;
}>;

export default async function LessonIdPage({ params }: { params: Params }) {
  const { courseId, lessonId } = await params;
  const queryClient = new QueryClient();
  const lesson = await queryClient.fetchQuery(
    adminLessonQueryOptions(lessonId, () => adminGetLesson(lessonId)),
  );
  return (
    <QueryHydrationBoundary queryClient={queryClient}>
      <ResetOnLeave>
        <LessonForm data={lesson} courseId={courseId} />
      </ResetOnLeave>
    </QueryHydrationBoundary>
  );
}
