"use client";
import type { EnrolledCourse } from "@vilearnest/api-client";
import Image from "next/image";
import { useTranslations } from "next-intl";
import { Badge } from "@/components/ui/badge";
import { buttonVariants } from "@/components/ui/button";
import { Card, CardContent } from "@/components/ui/card";
import { Progress } from "@/components/ui/progress";
import { Link } from "@/i18n/navigation";
import { levelLabel } from "@/lib/course-labels";
import { storageUrl } from "@/lib/storage-url";
import { useCourseSidebarIntentPrefetch } from "../hooks/use-course-player-query";
import { progressPercentage } from "../lib/course-progress";

interface iAppProps {
  data: EnrolledCourse;
}

export function CourseProgressCard({ data }: iAppProps) {
  const thumbnailUrl = storageUrl(data.fileKey);
  const tCourses = useTranslations("courses");
  const tDashboard = useTranslations("dashboard");
  const prefetchCourseSidebar = useCourseSidebarIntentPrefetch(data.slug);
  const { completedLessons, totalLessons } = data;
  const percentage = progressPercentage(completedLessons, totalLessons);
  return (
    <Card className="group relative py-0 gap-0 transition-shadow hover:shadow-md">
      <Badge className="pointer-events-none absolute top-2 right-2 z-10">
        {levelLabel(tCourses, data.level)}
      </Badge>
      <Image
        width={600}
        height={400}
        src={thumbnailUrl}
        className="w-full rounded-t-xl aspect-video h-full object-cover"
        alt={tCourses("thumbnailAlt")}
        sizes="(max-width: 768px) 100vw, (max-width: 1024px) 50vw, 33vw"
      />
      <CardContent className="p-4">
        <Link
          className="font-medium text-lg line-clamp-2 after:absolute after:inset-0 after:rounded-xl group-hover:underline"
          href={`/dashboard/${data.slug}`}
          onFocus={prefetchCourseSidebar}
          onPointerEnter={prefetchCourseSidebar}
          onTouchStart={prefetchCourseSidebar}
        >
          {data.title}
        </Link>
        <p className="line-clamp-2 text-sm text-muted-foreground leading-tight mt-2">
          {data.smallDescription}
        </p>
        <div className="space-y-4 mt-5">
          <div className="flex justify-between mb-1 text-sm">
            <p>{tDashboard("progress")}:</p>
            <div className="font-medium">{percentage}%</div>
          </div>
          <Progress value={percentage} className="h-1.5" />
          <p className="text-xs text-muted-foreground mt-1">
            {tDashboard("progressSummary", { completed: completedLessons, total: totalLessons })}
          </p>
        </div>
        <Link
          href={`/dashboard/${data.slug}`}
          className={buttonVariants({ className: "relative w-full mt-4" })}
          onFocus={prefetchCourseSidebar}
          onPointerEnter={prefetchCourseSidebar}
          onTouchStart={prefetchCourseSidebar}
        >
          {tCourses("learnMore")}
        </Link>
      </CardContent>
    </Card>
  );
}
