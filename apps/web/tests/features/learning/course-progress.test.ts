import {
  completeLesson,
  countLessons,
  progressPercentage,
  withoutEnrolled,
} from "@/features/learning/lib/course-progress";
import { createLearnerCourse } from "../../support/courses";

describe("course progress", () => {
  it("counts a completed lesson once, and only that lesson", () => {
    const course = createLearnerCourse();
    const once = completeLesson(course, "lesson-1");

    expect(countLessons(once)).toEqual({ completedLessons: 1, totalLessons: 2 });
    expect(completeLesson(once, "lesson-1")).toEqual(once);
    expect(completeLesson(course, "missing")).toEqual(course);
  });

  it("gives a whole percentage, also for a course without lessons", () => {
    expect(progressPercentage(1, 3)).toBe(33);
    expect(progressPercentage(0, 0)).toBe(0);
  });

  it("leaves out the courses that somebody already has", () => {
    expect(withoutEnrolled([{ id: "a" }, { id: "b" }], [{ id: "a" }])).toEqual([{ id: "b" }]);
  });
});
