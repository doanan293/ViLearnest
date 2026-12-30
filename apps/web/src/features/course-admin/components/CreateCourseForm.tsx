"use client";
import { ArrowLeft } from "lucide-react";
import { useTranslations } from "next-intl";
import { toast } from "sonner";
import { buttonVariants } from "@/components/ui/button";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";
import { useConfetti } from "@/hooks/use-confetti";
import { Link, useRouter } from "@/i18n/navigation";
import { useCreateAdminCourseMutation } from "../hooks/use-admin-course-mutations";
import type { CourseSchemaType } from "../lib/course-schemas";
import { CourseForm } from "./CourseForm";

/** Without a price: a course must not become free by accident. */
const EMPTY_COURSE: Partial<CourseSchemaType> = {
  titleEn: "",
  titleVi: "",
  smallDescriptionEn: "",
  smallDescriptionVi: "",
  descriptionEn: "",
  descriptionVi: "",
  fileKey: "",
  duration: 0,
  level: "Beginner",
  category: "Health & Fitness",
  status: "Draft",
  slug: "",
};

export function CreateCourseForm() {
  const createCourse = useCreateAdminCourseMutation();
  const router = useRouter();
  const t = useTranslations("admin");
  const tToasts = useTranslations("toasts");
  const { triggerConfetti } = useConfetti();

  function onSubmit(values: CourseSchemaType, reset: () => void) {
    createCourse.mutate(values, {
      onSuccess: () => {
        toast.success(tToasts("courseCreated"));
        triggerConfetti();
        reset();
        router.push("/admin/courses");
      },
    });
  }

  return (
    <>
      <div className="flex items-center gap-4">
        <Link
          href="/admin/courses"
          className={buttonVariants({ variant: "outline", size: "icon" })}
          aria-label={t("goBack")}
        >
          <ArrowLeft className="size-4" />
        </Link>
        <h1 className="text-2xl font-bold">{t("createCourses")}</h1>
      </div>
      <Card>
        <CardHeader>
          <CardTitle>{t("basicInformation")}</CardTitle>
          <CardDescription>{t("basicInformationDescription")}</CardDescription>
        </CardHeader>
        <CardContent>
          <CourseForm
            defaultValues={EMPTY_COURSE}
            isPending={createCourse.isPending}
            label={t("createCourse")}
            pendingLabel={t("creating")}
            onSubmit={onSubmit}
          />
        </CardContent>
      </Card>
    </>
  );
}
