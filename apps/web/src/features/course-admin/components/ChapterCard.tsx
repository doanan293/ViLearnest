import type { DraggableSyntheticListeners } from "@dnd-kit/core";
import { SortableContext, verticalListSortingStrategy } from "@dnd-kit/sortable";
import { ChevronDown, ChevronRight, FileText, GripVertical } from "lucide-react";
import { useTranslations } from "next-intl";
import { Button } from "@/components/ui/button";
import { Card } from "@/components/ui/card";
import { Collapsible, CollapsibleContent, CollapsibleTrigger } from "@/components/ui/collapsible";
import { Link } from "@/i18n/navigation";
import type { ChapterItem, LessonItem } from "../lib/course-structure";
import { DeleteChapter } from "./DeleteChapter";
import { DeleteLesson } from "./DeleteLesson";
import { NewLessonModal } from "./NewLessonModal";
import { SortableItem } from "./SortableItem";

interface LessonRowProps {
  courseId: string;
  chapterId: string;
  lesson: LessonItem;
}

function LessonRow({ chapterId, courseId, lesson }: LessonRowProps) {
  const t = useTranslations("admin");

  return (
    <SortableItem id={lesson.id} data={{ type: "lesson", chapterId }}>
      {(listeners) => (
        <div className="flex items-center justify-between p-2 hover:bg-accent rounded-sm">
          <div className="flex items-center gap-2">
            <Button
              variant="ghost"
              size="icon"
              className="touch-none"
              aria-label={t("moveNamed", { title: lesson.title })}
              {...listeners}
            >
              <GripVertical className="size-4" />
            </Button>
            <FileText className="size-4" />
            <Link href={`/admin/courses/${courseId}/${chapterId}/${lesson.id}`}>
              {lesson.title}
            </Link>
          </div>
          <DeleteLesson
            chapterId={chapterId}
            courseId={courseId}
            lessonId={lesson.id}
            title={lesson.title}
          />
        </div>
      )}
    </SortableItem>
  );
}

interface ChapterCardProps {
  courseId: string;
  chapter: ChapterItem;
  listeners: DraggableSyntheticListeners;
  onToggle: () => void;
}

export function ChapterCard({ chapter, courseId, listeners, onToggle }: ChapterCardProps) {
  const t = useTranslations("admin");
  const Chevron = chapter.isOpen ? ChevronDown : ChevronRight;

  return (
    <Card>
      <Collapsible open={chapter.isOpen} onOpenChange={onToggle}>
        <div className="flex items-center justify-between p-3 border-b border-border">
          <div className="flex items-center gap-2">
            <Button
              variant="ghost"
              size="icon"
              className="cursor-grab touch-none opacity-60 hover:opacity-100"
              aria-label={t("moveNamed", { title: chapter.title })}
              {...listeners}
            >
              <GripVertical className="size-4" />
            </Button>
            <CollapsibleTrigger asChild>
              <Button
                size="icon"
                variant="ghost"
                className="flex items-center"
                aria-label={t("lessonsNamed", { title: chapter.title })}
              >
                <Chevron className="size-4" />
              </Button>
            </CollapsibleTrigger>
            <p className="cursor-pointer hover:text-primary pl-2">{chapter.title}</p>
          </div>
          <DeleteChapter chapterId={chapter.id} courseId={courseId} title={chapter.title} />
        </div>
        <CollapsibleContent>
          <div className="p-1">
            <SortableContext
              items={chapter.lessons.map((lesson) => lesson.id)}
              strategy={verticalListSortingStrategy}
            >
              {chapter.lessons.map((lesson) => (
                <LessonRow
                  key={lesson.id}
                  courseId={courseId}
                  chapterId={chapter.id}
                  lesson={lesson}
                />
              ))}
            </SortableContext>
            <div className="p-2">
              <NewLessonModal chapterId={chapter.id} courseId={courseId} />
            </div>
          </div>
        </CollapsibleContent>
      </Collapsible>
    </Card>
  );
}
