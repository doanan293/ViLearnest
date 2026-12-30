import { AvailableCoursesSection, EnrolledCoursesSection } from "@/features/courses/server";

export default function DashboardPage() {
  return (
    <>
      <EnrolledCoursesSection />
      <AvailableCoursesSection />
    </>
  );
}
