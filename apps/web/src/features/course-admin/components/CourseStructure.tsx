"use client";
import {
  DndContext,
  KeyboardSensor,
  PointerSensor,
  rectIntersection,
  useSensor,
  useSensors,
} from "@dnd-kit/core";
import {
  SortableContext,
  sortableKeyboardCoordinates,
  verticalListSortingStrategy,
} from "@dnd-kit/sortable";
import type { AdminCourse } from "@vilearnest/api-client";
import { useTranslations } from "next-intl";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { useCourseStructure } from "../hooks/use-course-structure";
import { ChapterCard } from "./ChapterCard";
import { NewChapterModal } from "./NewChapterModal";
import { SortableItem } from "./SortableItem";

export function CourseStructure({ data }: { data: AdminCourse }) {
  const t = useTranslations("admin");
  const { chapters, onDragEnd, toggleChapter } = useCourseStructure(data);
  const sensors = useSensors(
    useSensor(PointerSensor),
    useSensor(KeyboardSensor, { coordinateGetter: sortableKeyboardCoordinates }),
  );

  return (
    <DndContext collisionDetection={rectIntersection} onDragEnd={onDragEnd} sensors={sensors}>
      <Card>
        <CardHeader className="flex flex-row items-center justify-between border-b border-border">
          <CardTitle>{t("chapters")}</CardTitle>
          <NewChapterModal courseId={data.id} />
        </CardHeader>
        <CardContent className="space-y-8">
          <SortableContext items={chapters} strategy={verticalListSortingStrategy}>
            {chapters.map((chapter) => (
              <SortableItem id={chapter.id} data={{ type: "chapter" }} key={chapter.id}>
                {(listeners) => (
                  <ChapterCard
                    chapter={chapter}
                    courseId={data.id}
                    listeners={listeners}
                    onToggle={() => toggleChapter(chapter.id)}
                  />
                )}
              </SortableItem>
            ))}
          </SortableContext>
        </CardContent>
      </Card>
    </DndContext>
  );
}
