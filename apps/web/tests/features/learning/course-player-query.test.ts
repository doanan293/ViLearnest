import { QueryClient } from "@tanstack/react-query";
import type { LearnerCourse, LessonPage } from "@vilearnest/api-client";
import { enrollmentStatusQueryOptions } from "@/features/enrollments/hooks/use-enrollment-status-query";
import {
  courseSidebarQueryOptions,
  lessonContentQueryOptions,
  markLessonCompleted,
  rollbackCoursePlayerProgress,
} from "@/features/learning/hooks/use-course-player-query";
import { queryKeys } from "@/lib/query-keys";
import { queryStaleTimes } from "@/lib/query-stale-times";
import { createLearnerCourse, createLessonPage } from "../../support/courses";

jest.mock("next-intl", () => ({
  useLocale: () => "en",
}));

describe("course player query helpers", () => {
  it("uses central query keys", () => {
    expect(courseSidebarQueryOptions("react-course", "vi").queryKey).toEqual(
      queryKeys.dashboard.courseSidebar("react-course", "vi"),
    );
    expect(lessonContentQueryOptions("lesson-1", "vi").queryKey).toEqual(
      queryKeys.dashboard.lessonContent("lesson-1", "vi"),
    );
    expect(enrollmentStatusQueryOptions("course-1").queryKey).toEqual(
      queryKeys.courses.enrollmentStatus("course-1"),
    );
    expect(courseSidebarQueryOptions("react-course", "en").staleTime).toBe(
      queryStaleTimes.coursePlayer,
    );
    expect(lessonContentQueryOptions("lesson-1", "en").staleTime).toBe(
      queryStaleTimes.coursePlayer,
    );
    expect(enrollmentStatusQueryOptions("course-1").staleTime).toBe(queryStaleTimes.enrollment);
  });

  it("marks lesson content and sidebar data completed with rollback support", () => {
    const queryClient = new QueryClient();
    const place = { slug: "ai-fast", lessonId: "lesson-1", locale: "en" } as const;
    const sidebarKey = queryKeys.dashboard.courseSidebar("ai-fast", "en");
    const lessonKey = queryKeys.dashboard.lessonContent("lesson-1", "en");
    const course = createLearnerCourse();
    const lesson = createLessonPage();
    queryClient.setQueryData(sidebarKey, course);
    queryClient.setQueryData(lessonKey, lesson);

    const snapshot = markLessonCompleted(queryClient, place);

    expect(queryClient.getQueryData<LessonPage>(lessonKey)?.completed).toBe(true);
    expect(
      queryClient
        .getQueryData<LearnerCourse>(sidebarKey)
        ?.chapters[0]?.lessons.map(({ completed }) => completed),
    ).toEqual([true, false]);

    rollbackCoursePlayerProgress(queryClient, place, snapshot);

    expect(queryClient.getQueryData(sidebarKey)).toEqual(course);
    expect(queryClient.getQueryData(lessonKey)).toEqual(lesson);
  });
});
