import { ResetOnLeave } from "@/components/general/ResetOnLeave";
import { CreateCourseForm } from "@/features/course-admin";

export default function CreateCoursePage() {
  return (
    <ResetOnLeave>
      <CreateCourseForm />
    </ResetOnLeave>
  );
}
