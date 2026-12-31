"use client";

import { Check, Play } from "lucide-react";
import { useTranslations } from "next-intl";
import { buttonVariants } from "@/components/ui/button";
import { Link } from "@/i18n/navigation";
import { cn } from "@/lib/utils";
import { useLessonContentIntentPrefetch } from "../hooks/use-course-player-query";

const ROW_COLORS = {
  completed:
    "bg-green-100 dark:bg-green-900/30 border-green-300 dark:border-green-700 hover:bg-green-200 dark:hover:bg-green-900/50 text-green-800 dark:text-green-200",
  active:
    "bg-primary/10 dark:bg-primary/20 border-primary/50 hover:bg-primary/20 dark:hover:bg-primary/30 text-primary",
};

function StatusIcon({ completed, isActive }: { completed: boolean; isActive: boolean }) {
  if (completed) {
    return (
      <div className="size-5 rounded-full bg-green-600 dark:bg-green-500 flex items-center justify-center">
        <Check className="size-3 text-white" />
      </div>
    );
  }

  return (
    <div
      className={cn(
        "size-5 rounded-full border-2 bg-background flex justify-center items-center",
        isActive
          ? "border-primary bg-primary/10 dark:bg-primary/20 "
          : "border-muted-foreground/60",
      )}
    >
      <Play
        className={cn("size-2.5 fill-current", isActive ? "text-primary" : "text-muted-foreground")}
      />
    </div>
  );
}

function titleColor(completed: boolean, isActive: boolean) {
  if (completed) return "text-green-800 dark:text-green-200";
  return isActive ? "text-primary font-semibold" : "text-foreground";
}

interface iAppProps {
  lesson: { id: string; title: string };
  /** Its place in the chapter, from 1. */
  number: number;
  slug: string;
  isActive: boolean;
  completed: boolean;
}

export function LessonItem({ lesson, number, slug, isActive, completed }: iAppProps) {
  const t = useTranslations("dashboard");
  const prefetchLesson = useLessonContentIntentPrefetch(lesson.id);

  return (
    <Link
      href={`/dashboard/${slug}/${lesson.id}`}
      onFocus={prefetchLesson}
      onPointerEnter={prefetchLesson}
      onTouchStart={prefetchLesson}
      className={buttonVariants({
        variant: "outline",
        className: cn(
          "w-full p-2.5 h-auto justify-start transition-all",
          completed && ROW_COLORS.completed,
          isActive && ROW_COLORS.active,
        ),
      })}
    >
      <div className="flex items-center gap-2.5 w-full min-w-0">
        <div className="shrink-0">
          <StatusIcon completed={completed} isActive={isActive} />
        </div>
        <div className="flex-1 text-left min-w-0">
          <p className={cn("text-xs font-medium truncate", titleColor(completed, isActive))}>
            {number}. {lesson.title}
          </p>
          {completed && (
            <p className="text-[10px] text-green-700 dark:text-green-300 font-medium">
              {t("completed")}
            </p>
          )}
          {isActive && !completed && (
            <p className="text-[10px] text-primary font-medium">{t("currentlyWatching")}</p>
          )}
        </div>
      </div>
    </Link>
  );
}
