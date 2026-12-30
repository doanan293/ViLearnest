import type { CourseDetail } from "@vilearnest/api-client";

/** How many lessons all chapters hold together. */
export function countLessons({ chapters }: Pick<CourseDetail, "chapters">) {
  return chapters.reduce((total, chapter) => total + chapter.lessons.length, 0);
}
