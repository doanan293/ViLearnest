import type { LearnerCourse } from "@vilearnest/api-client";

/** How much of a course is done, as a whole percentage. */
export function progressPercentage(completedLessons: number, totalLessons: number): number {
  return totalLessons > 0 ? Math.round((completedLessons / totalLessons) * 100) : 0;
}

/** Counts the lessons of a course and those that the learner completed. */
export function countLessons({ chapters }: Pick<LearnerCourse, "chapters">) {
  const lessons = chapters.flatMap((chapter) => chapter.lessons);
  return {
    totalLessons: lessons.length,
    completedLessons: lessons.filter((lesson) => lesson.completed).length,
  };
}

/** The same course with one more completed lesson. */
export function completeLesson(course: LearnerCourse, lessonId: string): LearnerCourse {
  return {
    ...course,
    chapters: course.chapters.map((chapter) => ({
      ...chapter,
      lessons: chapter.lessons.map((lesson) =>
        lesson.id === lessonId ? { ...lesson, completed: true } : lesson,
      ),
    })),
  };
}

/** The courses that the learner can still enroll in. */
export function withoutEnrolled<T extends { id: string }>(
  courses: T[],
  enrolled: { id: string }[],
): T[] {
  const ids = new Set(enrolled.map(({ id }) => id));
  return courses.filter(({ id }) => !ids.has(id));
}
