import { type QueryClient, useMutation, useQueryClient } from "@tanstack/react-query";
import type {
  AdminChapter,
  AdminCourse,
  AdminLesson,
  AdminLessonItem,
  LessonBody,
  NameBody,
  PlaceBody,
} from "@vilearnest/api-client";
import { browserApi } from "@/lib/api/browser";
import { queryKeys } from "@/lib/query-keys";
import { deleteReplacedFiles } from "../lib/delete-replaced-files";
import { getCourseSlug, refreshPublicCourses } from "../lib/refresh-public-course";

type Positioned = { id: string; position: number };

function sortByPosition<T extends Positioned>(items: T[]) {
  return [...items].sort((first, second) => first.position - second.position);
}

function moveTo<T extends Positioned>(items: T[], places: PlaceBody[]) {
  const positions = new Map(places.map(({ id, position }) => [id, position]));
  return sortByPosition(
    items.map((item) => ({ ...item, position: positions.get(item.id) ?? item.position })),
  );
}

function updateChapters(
  queryClient: QueryClient,
  courseId: string,
  update: (chapters: AdminChapter[]) => AdminChapter[],
) {
  queryClient.setQueryData<AdminCourse>(
    queryKeys.admin.courseStructure(courseId),
    (course) => course && { ...course, chapters: update(course.chapters) },
  );
}

function updateLessons(
  queryClient: QueryClient,
  courseId: string,
  chapterId: string,
  update: (lessons: AdminLessonItem[]) => AdminLessonItem[],
) {
  updateChapters(queryClient, courseId, (chapters) =>
    chapters.map((chapter) =>
      chapter.id === chapterId ? { ...chapter, lessons: update(chapter.lessons) } : chapter,
    ),
  );
}

/** Shows the chapters in their new order before the API has answered. */
export function applyReorderedStructure(
  queryClient: QueryClient,
  courseId: string,
  places: PlaceBody[],
) {
  updateChapters(queryClient, courseId, (chapters) => moveTo(chapters, places));
}

/** Shows the lessons of a chapter in their new order before the API has answered. */
export function applyReorderedLessons(
  queryClient: QueryClient,
  courseId: string,
  chapterId: string,
  places: PlaceBody[],
) {
  updateLessons(queryClient, courseId, chapterId, (lessons) => moveTo(lessons, places));
}

/** Shows the structure as it was before a change that failed. */
export function rollbackCourseStructure(
  queryClient: QueryClient,
  courseId: string,
  previous: AdminCourse | undefined,
) {
  queryClient.setQueryData(queryKeys.admin.courseStructure(courseId), previous);
}

/** Shows a new chapter. */
export function applyCreatedChapter(
  queryClient: QueryClient,
  courseId: string,
  chapter: AdminChapter,
) {
  updateChapters(queryClient, courseId, (chapters) => sortByPosition([...chapters, chapter]));
}

/** Hides a deleted chapter. */
export function applyDeletedChapter(queryClient: QueryClient, courseId: string, chapterId: string) {
  updateChapters(queryClient, courseId, (chapters) =>
    chapters.filter((chapter) => chapter.id !== chapterId),
  );
}

/** Shows a new lesson. */
export function applyCreatedLesson(
  queryClient: QueryClient,
  courseId: string,
  chapterId: string,
  lesson: AdminLessonItem,
) {
  updateLessons(queryClient, courseId, chapterId, (lessons) =>
    sortByPosition([...lessons, lesson]),
  );
}

/** Hides a deleted lesson. */
export function applyDeletedLesson(
  queryClient: QueryClient,
  courseId: string,
  chapterId: string,
  lessonId: string,
) {
  updateLessons(queryClient, courseId, chapterId, (lessons) =>
    lessons.filter((lesson) => lesson.id !== lessonId),
  );
}

/** After a saved change: for the admin, and for visitors. */
async function refreshCourse(queryClient: QueryClient, courseId: string) {
  reloadCourse(queryClient, courseId);
  await refreshPublicCourses(await getCourseSlug(queryClient, courseId));
}

function reloadCourse(queryClient: QueryClient, courseId: string) {
  void queryClient.invalidateQueries({ queryKey: queryKeys.admin.courseStructure(courseId) });
  void queryClient.invalidateQueries({ queryKey: queryKeys.admin.courses.detail(courseId) });
}

/** What both kinds of reordering share: show it at once, and undo it when the API refuses. */
function useOptimisticStructure<T>(
  courseId: string,
  apply: (client: QueryClient, input: T) => void,
) {
  const queryClient = useQueryClient();
  const queryKey = queryKeys.admin.courseStructure(courseId);

  return {
    onMutate: async (input: T) => {
      await queryClient.cancelQueries({ queryKey });
      const previous = queryClient.getQueryData<AdminCourse>(queryKey);
      apply(queryClient, input);
      return { previous };
    },
    onError: (_error: Error, _input: T, context?: { previous: AdminCourse | undefined }) =>
      rollbackCourseStructure(queryClient, courseId, context?.previous),
    onSuccess: () => refreshCourse(queryClient, courseId),
    onSettled: () => reloadCourse(queryClient, courseId),
  };
}

/** Saves a new order of chapters. */
export function useReorderChaptersMutation(courseId: string) {
  return useMutation({
    mutationFn: (items: PlaceBody[]) =>
      browserApi.PUT("/api/v1/admin/courses/{course_id}/chapters/order", {
        params: { path: { course_id: courseId } },
        body: { items },
      }),
    ...useOptimisticStructure<PlaceBody[]>(courseId, (queryClient, items) =>
      applyReorderedStructure(queryClient, courseId, items),
    ),
  });
}

type LessonOrder = { chapterId: string; items: PlaceBody[] };

/** Saves a new order of the lessons in one chapter. */
export function useReorderLessonsMutation(courseId: string) {
  return useMutation({
    mutationFn: ({ chapterId, items }: LessonOrder) =>
      browserApi.PUT("/api/v1/admin/chapters/{chapter_id}/lessons/order", {
        params: { path: { chapter_id: chapterId } },
        body: { items },
      }),
    ...useOptimisticStructure<LessonOrder>(courseId, (queryClient, { chapterId, items }) =>
      applyReorderedLessons(queryClient, courseId, chapterId, items),
    ),
  });
}

/** Adds a chapter to a course. */
export function useCreateChapterMutation(courseId: string) {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (body: NameBody) =>
      browserApi.POST("/api/v1/admin/courses/{course_id}/chapters", {
        params: { path: { course_id: courseId } },
        body,
      }),
    onSuccess: (chapter) => {
      applyCreatedChapter(queryClient, courseId, chapter);
      return refreshCourse(queryClient, courseId);
    },
  });
}

/** Deletes a chapter with its lessons. */
export function useDeleteChapterMutation(courseId: string) {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (chapterId: string) =>
      browserApi.DELETE("/api/v1/admin/chapters/{chapter_id}", {
        params: { path: { chapter_id: chapterId } },
      }),
    onSuccess: (_result, chapterId) => {
      applyDeletedChapter(queryClient, courseId, chapterId);
      return refreshCourse(queryClient, courseId);
    },
  });
}

/** Adds a lesson to a chapter. */
export function useCreateLessonMutation(courseId: string, chapterId: string) {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (body: NameBody) =>
      browserApi.POST("/api/v1/admin/chapters/{chapter_id}/lessons", {
        params: { path: { chapter_id: chapterId } },
        body,
      }),
    onSuccess: (lesson) => {
      applyCreatedLesson(queryClient, courseId, chapterId, lesson);
      return refreshCourse(queryClient, courseId);
    },
  });
}

/** Deletes a lesson. */
export function useDeleteLessonMutation(courseId: string, chapterId: string) {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (lessonId: string) =>
      browserApi.DELETE("/api/v1/admin/lessons/{lesson_id}", {
        params: { path: { lesson_id: lessonId } },
      }),
    onSuccess: (_result, lessonId) => {
      applyDeletedLesson(queryClient, courseId, chapterId, lessonId);
      queryClient.removeQueries({ queryKey: queryKeys.admin.lesson(lessonId) });
      return refreshCourse(queryClient, courseId);
    },
  });
}

/** Saves a lesson. */
export function useUpdateLessonMutation(courseId: string, lessonId: string) {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (body: LessonBody) =>
      browserApi.PUT("/api/v1/admin/lessons/{lesson_id}", {
        params: { path: { lesson_id: lessonId } },
        body,
      }),
    onSuccess: async (lesson) => {
      const lessonKey = queryKeys.admin.lesson(lessonId);
      const before = queryClient.getQueryData<AdminLesson>(lessonKey);
      queryClient.setQueryData(lessonKey, lesson);
      await refreshCourse(queryClient, courseId);
      await deleteReplacedFiles(
        [before?.videoKey, before?.thumbnailKey],
        [lesson.videoKey, lesson.thumbnailKey],
      );
    },
  });
}
