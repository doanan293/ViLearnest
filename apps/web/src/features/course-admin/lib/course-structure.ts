import { arrayMove } from "@dnd-kit/sortable";
import type { AdminCourse } from "@vilearnest/api-client";
import type { Locale } from "@/i18n/pathname";
import { displayTitle } from "@/lib/localized-text";

export type LessonItem = { id: string; title: string; order: number };
export type ChapterItem = LessonItem & { isOpen: boolean; lessons: LessonItem[] };

/** What was dropped, and what it was dropped on. */
export type Drop = {
  activeId: string;
  overId: string;
  overType: "chapter" | "lesson" | undefined;
  /** The chapter of the lesson it was dropped on. */
  overChapterId: string | undefined;
};

/** Names a message of the "admin" texts. */
export type DropProblem =
  | "chapterReorderUnknown"
  | "chapterReorderIndexMissing"
  | "lessonReorderChapterMissing"
  | "lessonReorderMissing";

const renumber = <T extends LessonItem>(items: T[]) =>
  items.map((item, index) => ({ ...item, order: index + 1 }));

/** Moves one item to the place of another, or nothing when either is missing. */
function move<T extends LessonItem>(items: T[], activeId: string, overId: string) {
  const from = items.findIndex(({ id }) => id === activeId);
  const to = items.findIndex(({ id }) => id === overId);
  return from === -1 || to === -1 ? undefined : renumber(arrayMove(items, from, to));
}

/** The chapters as the page lists them. New ones are open; the others stay as they were. */
export function toChapterItems(
  course: AdminCourse,
  locale: Locale,
  previous: ChapterItem[] = [],
): ChapterItem[] {
  return course.chapters.map((chapter) => ({
    id: chapter.id,
    title: displayTitle(chapter, locale),
    order: chapter.position,
    isOpen: previous.find(({ id }) => id === chapter.id)?.isOpen ?? true,
    lessons: chapter.lessons.map((lesson) => ({
      id: lesson.id,
      title: displayTitle(lesson, locale),
      order: lesson.position,
    })),
  }));
}

/** The chapters after one was dropped on another, or on a lesson of another. */
export function moveChapter(chapters: ChapterItem[], drop: Drop): ChapterItem[] | DropProblem {
  const targetId = drop.overType === "chapter" ? drop.overId : drop.overChapterId;
  if (!targetId) return "chapterReorderUnknown";
  return move(chapters, drop.activeId, targetId) ?? "chapterReorderIndexMissing";
}

/** A chapter's lessons after one was dropped on another of the same chapter. */
export function moveLesson(
  chapters: ChapterItem[],
  { activeId, overChapterId, overId }: Drop,
): { chapterId: string; lessons: LessonItem[] } | DropProblem {
  const chapter = chapters.find(({ id }) => id === overChapterId);
  if (!chapter) return "lessonReorderChapterMissing";
  const lessons = move(chapter.lessons, activeId, overId);
  return lessons ? { chapterId: chapter.id, lessons } : "lessonReorderMissing";
}
