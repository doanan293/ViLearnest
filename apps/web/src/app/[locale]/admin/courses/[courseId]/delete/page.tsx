import { DeleteCourse } from "@/features/course-admin";

type Params = Promise<{ courseId: string }>;

export default async function DeleteCoursePage({ params }: { params: Params }) {
  const { courseId } = await params;
  return <DeleteCourse courseId={courseId} />;
}
