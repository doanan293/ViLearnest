"use client";
import type { AdminCourse } from "@vilearnest/api-client";
import { useTranslations } from "next-intl";
import { toast } from "sonner";
import { useRouter } from "@/i18n/navigation";
import { useEditAdminCourseMutation } from "../hooks/use-admin-course-mutations";
import type { CourseSchemaType } from "../lib/course-schemas";
import { CourseForm } from "./CourseForm";

function toFormValues(course: AdminCourse): CourseSchemaType {
  return {
    titleEn: course.titleEn ?? "",
    titleVi: course.titleVi ?? "",
    smallDescriptionEn: course.smallDescriptionEn ?? "",
    smallDescriptionVi: course.smallDescriptionVi ?? "",
    descriptionEn: course.descriptionEn ?? "",
    descriptionVi: course.descriptionVi ?? "",
    fileKey: course.fileKey,
    price: course.price,
    duration: course.duration,
    level: course.level,
    category: course.category as CourseSchemaType["category"],
    status: course.status,
    slug: course.slug,
  };
}

export function EditCourseForm({ data }: { data: AdminCourse }) {
  const editCourse = useEditAdminCourseMutation(data.id);
  const router = useRouter();
  const t = useTranslations("admin");
  const tToasts = useTranslations("toasts");

  function onSubmit(values: CourseSchemaType) {
    editCourse.mutate(values, {
      onSuccess: () => {
        toast.success(tToasts("courseUpdated"));
        router.push("/admin/courses");
      },
    });
  }

  return (
    <CourseForm
      defaultValues={toFormValues(data)}
      isPending={editCourse.isPending}
      label={t("updateCourse")}
      pendingLabel={t("uploading")}
      onSubmit={onSubmit}
    />
  );
}
