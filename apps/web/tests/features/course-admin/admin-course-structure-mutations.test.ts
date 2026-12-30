import { QueryClient } from "@tanstack/react-query";
import type { AdminCourse } from "@vilearnest/api-client";
import {
  applyCreatedChapter,
  applyCreatedLesson,
  applyDeletedChapter,
  applyDeletedLesson,
  applyReorderedLessons,
  applyReorderedStructure,
  rollbackCourseStructure,
} from "@/features/course-admin/hooks/use-admin-course-structure-mutations";
import { queryKeys } from "@/lib/query-keys";
import {
  createAdminChapter,
  createAdminCourse,
  createAdminLessonItem,
} from "../../support/courses";

jest.mock("@/features/course-admin/api/refresh-course-cache", () => ({
  refreshCourseCache: jest.fn(),
}));

function createStructure(chapters: Record<string, string[]>) {
  return createAdminCourse({
    id: "course-1",
    chapters: Object.entries(chapters).map(([id, lessonIds], position) =>
      createAdminChapter({
        id,
        position,
        lessons: lessonIds.map((lessonId, index) =>
          createAdminLessonItem({ id: lessonId, position: index }),
        ),
      }),
    ),
  });
}

const key = queryKeys.admin.courseStructure("course-1");
const twoChapters = createStructure({ "chapter-1": ["lesson-1"], "chapter-2": ["lesson-2"] });
const twoLessons = createStructure({ "chapter-1": ["lesson-1", "lesson-2"] });

function clientWith(course: AdminCourse) {
  const queryClient = new QueryClient();
  queryClient.setQueryData(key, course);
  return queryClient;
}

/** The order that the page shows, by id. */
function shownOrder(queryClient: QueryClient) {
  return queryClient
    .getQueryData<AdminCourse>(key)
    ?.chapters.map(({ id, position, lessons }) => [id, position, lessons.map((item) => item.id)]);
}

describe("admin course structure cache helpers", () => {
  it("optimistically reorders course structure", () => {
    const queryClient = clientWith(twoChapters);

    applyReorderedStructure(queryClient, "course-1", [
      { id: "chapter-2", position: 0 },
      { id: "chapter-1", position: 1 },
    ]);

    expect(shownOrder(queryClient)).toEqual([
      ["chapter-2", 0, ["lesson-2"]],
      ["chapter-1", 1, ["lesson-1"]],
    ]);
  });

  it("applies and rolls back lesson reorder in the course structure cache", () => {
    const queryClient = clientWith(twoLessons);

    applyReorderedLessons(queryClient, "course-1", "chapter-1", [
      { id: "lesson-2", position: 0 },
      { id: "lesson-1", position: 1 },
    ]);
    expect(shownOrder(queryClient)).toEqual([["chapter-1", 0, ["lesson-2", "lesson-1"]]]);

    rollbackCourseStructure(queryClient, "course-1", twoLessons);
    expect(queryClient.getQueryData(key)).toEqual(twoLessons);
  });

  it("applies created and deleted chapters and lessons to the structure cache", () => {
    const queryClient = clientWith(twoChapters);

    applyCreatedChapter(
      queryClient,
      "course-1",
      createAdminChapter({ id: "chapter-3", position: 2 }),
    );
    applyCreatedLesson(
      queryClient,
      "course-1",
      "chapter-3",
      createAdminLessonItem({ id: "lesson-3" }),
    );
    expect(shownOrder(queryClient)).toContainEqual(["chapter-3", 2, ["lesson-3"]]);

    applyDeletedLesson(queryClient, "course-1", "chapter-1", "lesson-1");
    applyDeletedChapter(queryClient, "course-1", "chapter-3");
    expect(shownOrder(queryClient)).toEqual([
      ["chapter-1", 0, []],
      ["chapter-2", 1, ["lesson-2"]],
    ]);
  });
});
