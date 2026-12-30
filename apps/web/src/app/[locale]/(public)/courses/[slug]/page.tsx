import { notFound } from "next/navigation";
import { CourseOffer, CourseOutline, CourseOverview } from "@/features/courses";
import { getPublicCourse } from "@/features/courses/server";
import { EnrollmentCta } from "@/features/enrollments";
import type { Locale } from "@/i18n/pathname";

type Params = Promise<{ locale: string; slug: string }>;

export default async function SlugPage({ params }: { params: Params }) {
  const { locale, slug } = await params;
  const result = await getPublicCourse(slug, locale as Locale);
  if (!result.ok) notFound();
  const { course } = result;

  return (
    <div className="grid grid-cols-1 gap-8 lg:grid-cols-3 mt-5">
      <div className="order-1 lg:col-span-2">
        <CourseOverview course={course} />
        <CourseOutline course={course} />
      </div>
      <div className="order-2 lg:col-span-1">
        <div className="sticky top-20">
          <CourseOffer course={course}>
            <EnrollmentCta courseId={course.id} />
          </CourseOffer>
        </div>
      </div>
    </div>
  );
}
