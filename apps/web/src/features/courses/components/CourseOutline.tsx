import { IconChevronDown, IconPlayerPlay } from "@tabler/icons-react";
import type { CourseDetail } from "@vilearnest/api-client";
import { useTranslations } from "next-intl";
import { Badge } from "@/components/ui/badge";
import { Card, CardContent } from "@/components/ui/card";
import { Collapsible, CollapsibleContent, CollapsibleTrigger } from "@/components/ui/collapsible";
import { countLessons } from "../lib/count-lessons";

type Chapter = CourseDetail["chapters"][number];

function LessonRow({ title, number }: { title: string; number: number }) {
  const t = useTranslations("courses");

  return (
    <div className="flex items-center gap-4 rounded-lg p-3 hover:bg-accent transition-colors">
      <div className="flex size-8 items-center justify-center rounded-full bg-background border-2 border-primary/20">
        <IconPlayerPlay className="size-4 text-muted-foreground group-hover:text-primary transition-colors" />
      </div>

      <div className="flex-1">
        <p className="font-medium text-sm">{title}</p>
        <p className="text-xs text-muted-foreground mt-1">
          {t("lesson")} {number}
        </p>
      </div>
    </div>
  );
}

function ChapterCard({ chapter, index }: { chapter: Chapter; index: number }) {
  const t = useTranslations("courses");

  return (
    <Collapsible defaultOpen={index === 0}>
      <Card className="p-0 overflow-hidden border-2 transition-all duration-200 hover:shadow-md gap-0">
        <CollapsibleTrigger>
          <div>
            <CardContent className="p-6 hover:bg-muted/50 transition-colors">
              <div className="flex items-center justify-between">
                <div className="flex items-center gap-4">
                  <p className="flex size-10 items-center justify-center rounded-full bg-primary/10 text-primary font-semibold">
                    {index + 1}
                  </p>
                  <div>
                    <h3 className="text-xl font-semibold text-left">{chapter.title}</h3>
                    <p className="text-sm text-muted-foreground mt-1 text-left">
                      {chapter.lessons.length} {t("lessons")}
                    </p>
                  </div>
                </div>
                <div className="flex items-center gap-3">
                  <Badge variant="outline" className="text-xs">
                    {chapter.lessons.length} {t("lessons")}
                  </Badge>
                  <IconChevronDown className="size-5 text-muted-foreground" />
                </div>
              </div>
            </CardContent>
          </div>
        </CollapsibleTrigger>
        <CollapsibleContent>
          <div className="border-t bg-muted/20">
            <div className="p-6 pt-4 space-y-3">
              {chapter.lessons.map((lesson, lessonIndex) => (
                <LessonRow key={lesson.id} title={lesson.title} number={lessonIndex + 1} />
              ))}
            </div>
          </div>
        </CollapsibleContent>
      </Card>
    </Collapsible>
  );
}

/** The chapters of a course with their lessons. */
export function CourseOutline({ course }: { course: CourseDetail }) {
  const t = useTranslations("courses");

  return (
    <div className="mt-12 space-y-6">
      <div className="flex items-center justify-between">
        <h2 className="text-3xl font-semibold tracking-tight">{t("contentTitle")}</h2>
        <div>
          {course.chapters.length} {t("chapters")} | {countLessons(course)} {t("lessons")}
        </div>
      </div>
      <div className="space-y-4">
        {course.chapters.map((chapter, index) => (
          <ChapterCard key={chapter.id} chapter={chapter} index={index} />
        ))}
      </div>
    </div>
  );
}
