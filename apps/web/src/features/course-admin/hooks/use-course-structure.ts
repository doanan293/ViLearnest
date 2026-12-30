import type { DragEndEvent } from "@dnd-kit/core";
import type { AdminCourse } from "@vilearnest/api-client";
import { useLocale, useTranslations } from "next-intl";
import { useEffect, useState } from "react";
import { toast } from "sonner";
import type { Locale } from "@/i18n/pathname";
import {
  type ChapterItem,
  type Drop,
  type LessonItem,
  moveChapter,
  moveLesson,
  toChapterItems,
} from "../lib/course-structure";
import {
  useReorderChaptersMutation,
  useReorderLessonsMutation,
} from "./use-admin-course-structure-mutations";

const toPlaces = (items: LessonItem[]) => items.map(({ id, order }) => ({ id, position: order }));

function toDrop({ active, over }: DragEndEvent): Drop | undefined {
  if (!over || active.id === over.id) return undefined;
  return {
    activeId: String(active.id),
    overId: String(over.id),
    overType: over.data.current?.type,
    overChapterId: over.data.current?.chapterId,
  };
}

/** The chapters of a course on the page, and what dragging them does. */
export function useCourseStructure(course: AdminCourse) {
  const t = useTranslations("admin");
  const tToasts = useTranslations("toasts");
  const locale = useLocale() as Locale;
  const reorderChapters = useReorderChaptersMutation(course.id);
  const reorderLessons = useReorderLessonsMutation(course.id);
  const [chapters, setChapters] = useState(() => toChapterItems(course, locale));

  useEffect(() => {
    setChapters((previous) => toChapterItems(course, locale, previous));
  }, [course, locale]);

  function dropChapter(drop: Drop) {
    const moved = moveChapter(chapters, drop);
    if (typeof moved === "string") {
      toast.error(t(moved));
      return;
    }
    setChapters(moved);
    reorderChapters.mutate(toPlaces(moved), {
      onSuccess: () => toast.success(tToasts("chaptersReordered")),
      onError: () => setChapters(chapters),
    });
  }

  function dropLesson(drop: Drop) {
    const moved = moveLesson(chapters, drop);
    if (typeof moved === "string") {
      toast.error(t(moved));
      return;
    }
    const { chapterId, lessons } = moved;
    updateChapter(chapterId, () => ({ lessons }));
    reorderLessons.mutate(
      { chapterId, items: toPlaces(lessons) },
      {
        onSuccess: () => toast.success(t("lessonsReordered")),
        onError: () => setChapters(chapters),
      },
    );
  }

  function updateChapter(id: string, change: (chapter: ChapterItem) => Partial<ChapterItem>) {
    setChapters(
      chapters.map((chapter) => (chapter.id === id ? { ...chapter, ...change(chapter) } : chapter)),
    );
  }

  function onDragEnd(event: DragEndEvent) {
    const drop = toDrop(event);
    if (!drop) return;
    const type = event.active.data.current?.type;
    if (type === "chapter") dropChapter(drop);
    if (type === "lesson" && drop.overType === "lesson") dropLesson(drop);
  }

  return {
    chapters,
    onDragEnd,
    toggleChapter: (id: string) => updateChapter(id, ({ isOpen }) => ({ isOpen: !isOpen })),
  };
}
