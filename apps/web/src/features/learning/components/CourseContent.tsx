"use client";
import { CheckCircle } from "lucide-react";
import { useTranslations } from "next-intl";
import { toast } from "sonner";
import { Button } from "@/components/ui/button";
import { RenderDescription } from "@/features/courses";
import { useConfetti } from "@/hooks/use-confetti";
import { useCompleteLessonMutation } from "../hooks/use-complete-lesson-mutation";
import { useLessonContentQuery } from "../hooks/use-course-player-query";
import { LessonSkeleton } from "./LessonSkeleton";
import { LessonVideo } from "./LessonVideo";

interface iAppProps {
  lessonId: string;
}

export function CourseContent({ lessonId }: iAppProps) {
  const markComplete = useCompleteLessonMutation();
  const { data } = useLessonContentQuery(lessonId);
  const { triggerConfetti } = useConfetti();
  const t = useTranslations("dashboard");
  const tToasts = useTranslations("toasts");

  if (!data) {
    return <LessonSkeleton />;
  }

  const lesson = data;

  function onSubmit() {
    markComplete.mutate(
      { lessonId: lesson.id, slug: lesson.course.slug },
      {
        onSuccess: () => {
          toast.success(tToasts("lessonCompleted"));
          triggerConfetti();
        },
      },
    );
  }

  return (
    <div className="flex flex-col h-full bg-background pl-6">
      <LessonVideo thumbnailKey={lesson.thumbnailKey} videoKey={lesson.videoKey} />
      <div className="py-4 border-b">
        {lesson.completed ? (
          <Button variant="outline" className="bg-green-500/10 text-green-500 hover:text-green-600">
            <CheckCircle className="size-4 mr-2 text-green-500" />
            {t("completed")}
          </Button>
        ) : (
          <Button variant="outline" onClick={onSubmit} disabled={markComplete.isPending}>
            <CheckCircle className="size-4 mr-2 text-green-500" />
            {t("markAsComplete")}
          </Button>
        )}
      </div>
      <div className="space-y-3 pt-3">
        <h1 className="text-3xl font-bold tracking-tight text-foreground">{lesson.title}</h1>
        {lesson.description && <RenderDescription json={JSON.parse(lesson.description)} />}
      </div>
    </div>
  );
}
