import { IconCategory, IconChartBar, IconClock } from "@tabler/icons-react";
import type { CourseDetail } from "@vilearnest/api-client";
import Image from "next/image";
import { useTranslations } from "next-intl";
import { Badge } from "@/components/ui/badge";
import { Separator } from "@/components/ui/separator";
import { categoryLabel, levelLabel } from "@/lib/course-labels";
import { env } from "@/lib/env";
import { RenderDescription } from "./RenderDescription";

/** Cover, title and description of a course. */
export function CourseOverview({ course }: { course: CourseDetail }) {
  const t = useTranslations("courses");

  return (
    <>
      <div className="relative aspect-video w-full overflow-hidden rounded-xl shadow-lg">
        <Image
          src={`https://${env.NEXT_PUBLIC_S3_BUCKET_NAME_IMAGES}.t3.storage.dev/${course.fileKey}`}
          alt={course.title}
          fill
          className="object-cover"
          sizes="(max-width: 1024px) 100vw, 66vw"
          priority
        />
      </div>
      <div className="mt-8 space-y-6">
        <div className="space-y-4">
          <h1 className="text-4xl font-bold tracking-tight">{course.title}</h1>
          <p className="text-lg text-muted-foreground leading-relaxed line-clamp-2">
            {course.smallDescription}
          </p>
        </div>
        <div className="flex flex-wrap gap-3">
          <Badge className="flex items-center gap-1 px-3 py-1">
            <IconChartBar className="size-4" />
            <span>{levelLabel(t, course.level)}</span>
          </Badge>
          <Badge className="flex items-center gap-1 px-3 py-1">
            <IconCategory className="size-4" />
            <span>{categoryLabel(t, course.category)}</span>
          </Badge>
          <Badge className="flex items-center gap-1 px-3 py-1">
            <IconClock className="size-4" />
            <span>
              {course.duration} {t("hours")}
            </span>
          </Badge>
        </div>
        <Separator className="my-8" />
        <div className="space-y-6">
          <h2 className="text-3xl font-semibold tracking-tight">{t("descriptionTitle")}</h2>
          <RenderDescription json={course.description ? JSON.parse(course.description) : null} />
        </div>
      </div>
    </>
  );
}
