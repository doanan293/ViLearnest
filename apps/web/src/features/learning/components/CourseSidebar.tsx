"use client";
import { ChevronDown, Play } from "lucide-react";
import { useTranslations } from "next-intl";
import { Button } from "@/components/ui/button";
import { Collapsible, CollapsibleContent, CollapsibleTrigger } from "@/components/ui/collapsible";
import { Progress } from "@/components/ui/progress";
import { usePathname } from "@/i18n/navigation";
import { categoryLabel } from "@/lib/course-labels";
import { useCourseSidebarQuery } from "../hooks/use-course-player-query";
import { countLessons, progressPercentage } from "../lib/course-progress";
import { LessonItem } from "./LessonItem";

export function CourseSidebar({ slug }: { slug: string }) {
  const pathname = usePathname();
  const t = useTranslations("dashboard");
  const tCourses = useTranslations("courses");
  const currentLessonId = pathname.split("/").pop();
  const { data: course } = useCourseSidebarQuery(slug);

  if (!course) {
    return null;
  }

  const { completedLessons, totalLessons } = countLessons(course);
  const currentChapter = course.chapters.findIndex((chapter) =>
    chapter.lessons.some((lesson) => lesson.id === currentLessonId),
  );
  const percentage = progressPercentage(completedLessons, totalLessons);

  return (
    <div className="flex flex-col h-full">
      <div className="pb-4 border-b border-border">
        <div className="flex items-center gap-3 mb-3">
          <div className="size-10 rounded-lg bg-primary/10 flex items-center justify-center shrink-0">
            <Play className="size-5 text-primary" />
          </div>
          <div className="flex-1 min-w-0">
            <h1 className="font-semibold text-base leading-tight truncate">{course.title}</h1>
            <p className="text-xs text-muted-foreground mt-1 truncate">
              {categoryLabel(tCourses, course.category)}
            </p>
          </div>
        </div>
        <div className="space-y-2">
          <div className="flex justify-between text-xs">
            <span className="text-muted-foreground">{t("progress")}</span>
            <span className="font-medium">
              {completedLessons}/{totalLessons} {t("lessons")}
            </span>
          </div>
          <Progress value={percentage} className="h-1.5" />
          <p className="text-xs text-muted-foreground">
            {percentage}% {t("complete")}
          </p>
        </div>
      </div>
      <div className="py-4 space-y-3">
        {course.chapters.map((chapter, index) => (
          <Collapsible key={chapter.id} defaultOpen={index === Math.max(currentChapter, 0)}>
            <CollapsibleTrigger asChild>
              <Button variant="outline" className="group w-full p-3 h-auto flex items-center gap-2">
                <div className="shrink-0">
                  <ChevronDown className="size-4 text-primary transition-transform group-data-[state=open]:rotate-180" />
                </div>
                <div className="flex-1 text-left min-w-0">
                  <p className="font-semibold text-sm truncate text-foreground">
                    {index + 1}: {chapter.title}
                  </p>
                  <p className="text-[10px] text-muted-foreground font-medium truncate">
                    {chapter.lessons.length} {t("lessons")}
                  </p>
                </div>
              </Button>
            </CollapsibleTrigger>
            <CollapsibleContent className="mt-3 pl-6 border-l-2 space-y-3">
              {chapter.lessons.map((lesson, lessonIndex) => (
                <LessonItem
                  key={lesson.id}
                  lesson={lesson}
                  number={lessonIndex + 1}
                  slug={course.slug}
                  isActive={currentLessonId === lesson.id}
                  completed={lesson.completed}
                />
              ))}
            </CollapsibleContent>
          </Collapsible>
        ))}
      </div>
    </div>
  );
}
