"use client";

import type { CourseSummary } from "@vilearnest/api-client";
import { School, TimerIcon } from "lucide-react";
import Image from "next/image";
import { useTranslations } from "next-intl";
import { Badge } from "@/components/ui/badge";
import { buttonVariants } from "@/components/ui/button";
import { Card, CardContent } from "@/components/ui/card";
import { Skeleton } from "@/components/ui/skeleton";
import { useEnrollmentStatusIntentPrefetch } from "@/features/enrollments";
import { Link } from "@/i18n/navigation";
import { categoryLabel, levelLabel } from "@/lib/course-labels";
import { storageUrl } from "@/lib/storage-url";

interface iAppProps {
  data: CourseSummary;
}

export function PublicCourseCard({ data }: iAppProps) {
  const thumbnailUrl = storageUrl(data.fileKey);
  const t = useTranslations("courses");
  const prefetchEnrollmentStatus = useEnrollmentStatusIntentPrefetch(data.id);

  return (
    <Card className="group relative py-0 gap-0 transition-shadow hover:shadow-md">
      <Badge className="pointer-events-none absolute top-2 right-2 z-10">
        {levelLabel(t, data.level)}
      </Badge>
      <Image
        width={600}
        height={400}
        src={thumbnailUrl}
        className="w-full rounded-t-xl aspect-video h-full object-cover"
        alt={t("thumbnailAlt")}
        sizes="(max-width: 768px) 100vw, (max-width: 1024px) 50vw, 33vw"
      />
      <CardContent className="p-4">
        <Link
          className="font-medium text-lg line-clamp-2 after:absolute after:inset-0 after:rounded-xl group-hover:underline"
          href={`/courses/${data.slug}`}
          onFocus={prefetchEnrollmentStatus}
          onPointerEnter={prefetchEnrollmentStatus}
          onTouchStart={prefetchEnrollmentStatus}
        >
          {data.title}
        </Link>
        <p className="line-clamp-2 text-sm text-muted-foreground leading-tight mt-2">
          {data.smallDescription}
        </p>
        <div className="mt-4 flex items-center gap-x-5">
          <div className="flex items-center gap-x-2">
            <TimerIcon className="size-6 p-1 rounded-md text-primary bg-primary/10" />
            <p className="text-sm text-muted-foreground">{t("hours", { count: data.duration })}</p>
          </div>
          <div className="flex items-center gap-x-2">
            <School className="size-6 p-1 rounded-md text-primary bg-primary/10" />
            <p className="text-sm text-muted-foreground">{categoryLabel(t, data.category)}</p>
          </div>
        </div>
        <Link
          href={`/courses/${data.slug}`}
          className={buttonVariants({ className: "relative w-full mt-4" })}
          onFocus={prefetchEnrollmentStatus}
          onPointerEnter={prefetchEnrollmentStatus}
          onTouchStart={prefetchEnrollmentStatus}
        >
          {t("learnMore")}
        </Link>
      </CardContent>
    </Card>
  );
}

export function PublicCourseCardSkeleton() {
  return (
    <Card className="group relative py-0 gap-0">
      <div className="absolute top-2 right-2 z-10 flex items-center">
        <Skeleton className="h-6 w-20 rounded-full" />
      </div>
      <div className="w-full relative h-fit">
        <Skeleton className="w-full rounded-t-xl aspect-video" />
      </div>
      <CardContent className="p-4">
        <div className="space-y-2">
          <Skeleton className="h-6 w-full" />
          <Skeleton className="h-6 w-3/4" />
        </div>
        <div className="mt-4 flex items-center gap-x-5">
          <div className="flex items-center gap-x-2">
            <Skeleton className="size-6 rounded-md" />
            <Skeleton className="h-4 w-8" />
          </div>
          <div className="flex items-center gap-x-2">
            <Skeleton className="size-6 rounded-md" />
            <Skeleton className="h-4 w-8" />
          </div>
        </div>
        <Skeleton className="mt-4 w-full h-10 rounded-md" />
      </CardContent>
    </Card>
  );
}
