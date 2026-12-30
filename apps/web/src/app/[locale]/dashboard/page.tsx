import { AvailableCoursesSection, EnrolledCoursesSection } from "@/features/learning/server";

export default function DashboardPage() {
  return (
    <>
      <EnrolledCoursesSection />
      <AvailableCoursesSection />
    </>
  );
}
