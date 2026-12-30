import type { CourseSidebarDataType } from "../api/get-course-sidebar-data";

export type CourseProgressCourse = CourseSidebarDataType["course"];

export function completeLessonInCourse(
  course: CourseProgressCourse,
  lessonId: string,
): CourseProgressCourse {
  let didChange = false;

  const chapter = course.chapter.map((chapterItem) => {
    let chapterChanged = false;
    const lessons = chapterItem.lessons.map((lesson) => {
      if (lesson.id !== lessonId) {
        return lesson;
      }

      const isAlreadyCompleted = lesson.lessonProgess.some(
        (progress) => progress.lessonId === lessonId && progress.completed,
      );

      if (isAlreadyCompleted) {
        return lesson;
      }

      didChange = true;
      chapterChanged = true;

      return {
        ...lesson,
        lessonProgess: [...lesson.lessonProgess, { completed: true, lessonId }],
      };
    });

    return chapterChanged ? { ...chapterItem, lessons } : chapterItem;
  });

  return didChange ? { ...course, chapter } : course;
}
