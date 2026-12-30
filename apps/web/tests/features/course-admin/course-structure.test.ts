import {
  type ChapterItem,
  type Drop,
  moveChapter,
  moveLesson,
  toChapterItems,
} from "@/features/course-admin/lib/course-structure";
import { createAdminChapter, createAdminCourse } from "../../support/courses";

const lessons = ["l1", "l2", "l3"].map((id, index) => ({ id, title: id, order: index + 1 }));
const chapters: ChapterItem[] = [
  { id: "c1", title: "c1", order: 1, isOpen: true, lessons },
  { id: "c2", title: "c2", order: 2, isOpen: false, lessons: [] },
];
const drop = (change: Partial<Drop>): Drop => ({
  activeId: "c1",
  overId: "c2",
  overType: "chapter",
  overChapterId: undefined,
  ...change,
});

const order = (items: unknown) =>
  (items as ChapterItem[]).map((item) => `${item.order}:${item.id}`);

describe("moving chapters", () => {
  it("numbers them again after a move", () => {
    expect(order(moveChapter(chapters, drop({})))).toEqual(["1:c2", "2:c1"]);
  });

  it("takes a lesson for the chapter that holds it", () => {
    const onLesson = drop({
      activeId: "c2",
      overId: "l2",
      overType: "lesson",
      overChapterId: "c1",
    });
    expect(order(moveChapter(chapters, onLesson))).toEqual(["1:c2", "2:c1"]);
  });

  it("names what is wrong", () => {
    expect(moveChapter(chapters, drop({ overType: undefined }))).toBe("chapterReorderUnknown");
    expect(moveChapter(chapters, drop({ overId: "gone" }))).toBe("chapterReorderIndexMissing");
  });
});

describe("moving lessons", () => {
  const onLesson = drop({
    activeId: "l1",
    overId: "l3",
    overType: "lesson",
    overChapterId: "c1",
  });

  it("numbers the lessons of the chapter again", () => {
    const moved = moveLesson(chapters, onLesson);
    expect(moved).toMatchObject({ chapterId: "c1" });
    expect(order((moved as { lessons: unknown }).lessons)).toEqual(["1:l2", "2:l3", "3:l1"]);
  });

  it("does not move a lesson to another chapter", () => {
    expect(moveLesson(chapters, { ...onLesson, overChapterId: "c2" })).toBe("lessonReorderMissing");
    expect(moveLesson(chapters, { ...onLesson, overChapterId: "gone" })).toBe(
      "lessonReorderChapterMissing",
    );
  });
});

it("keeps a closed chapter closed when the course is loaded again", () => {
  const course = createAdminCourse({ chapters: [createAdminChapter()] });
  const first = toChapterItems(course, "en");
  expect(first[0]?.isOpen).toBe(true);

  const closed = first.map((chapter) => ({ ...chapter, isOpen: false }));
  expect(toChapterItems(course, "en", closed)[0]?.isOpen).toBe(false);
});
