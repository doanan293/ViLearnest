import { QueryClient, QueryClientProvider, useQueryClient } from "@tanstack/react-query";
import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import type React from "react";
import { CourseSidebar } from "@/features/learning/components/CourseSidebar";
import { markLessonCompleted } from "@/features/learning/hooks/use-course-player-query";
import { queryKeys } from "@/lib/query-keys";
import { createLearnerCourse } from "../../support/courses";

jest.mock("next-intl", () => ({
  useLocale: () => "en",
  useTranslations: () => (key: string) => key,
}));

jest.mock("@/i18n/navigation", () => ({
  Link: ({
    children,
    className,
    href,
  }: {
    children: React.ReactNode;
    className?: string;
    href: string;
  }) => (
    <a className={className} href={href}>
      {children}
    </a>
  ),
  usePathname: () => "/en/dashboard/ai-fast/lesson-1",
}));

function CompleteLessonButton() {
  const queryClient = useQueryClient();

  return (
    <button
      type="button"
      onClick={() =>
        markLessonCompleted(queryClient, { slug: "ai-fast", lessonId: "lesson-1", locale: "en" })
      }
    >
      Complete lesson one
    </button>
  );
}

function createQueryClient() {
  return new QueryClient({
    defaultOptions: {
      queries: {
        retry: false,
        staleTime: Number.POSITIVE_INFINITY,
      },
    },
  });
}

describe("CourseSidebar progress cache", () => {
  it("updates progress immediately when query cache marks a lesson complete", async () => {
    const queryClient = createQueryClient();
    queryClient.setQueryData(
      queryKeys.dashboard.courseSidebar("ai-fast", "en"),
      createLearnerCourse(),
    );

    render(
      <QueryClientProvider client={queryClient}>
        <CourseSidebar slug="ai-fast" />
        <CompleteLessonButton />
      </QueryClientProvider>,
    );

    expect(screen.getByText("0/2 lessons")).toBeInTheDocument();

    fireEvent.click(screen.getByRole("button", { name: "Complete lesson one" }));

    await waitFor(() => expect(screen.getByText("1/2 lessons")).toBeInTheDocument());
    expect(screen.getByText("50% complete")).toBeInTheDocument();
    expect(screen.getByText("completed")).toBeInTheDocument();
  });
});

describe("the outline of a course beside a lesson", () => {
  const lesson = (id: string, title: string, position: number) => ({
    id,
    title,
    position,
    completed: false,
  });

  it("counts without gaps and opens the chapter with the current lesson", () => {
    const queryClient = createQueryClient();
    // The first chapter and the first lesson of the last one were deleted.
    queryClient.setQueryData(queryKeys.dashboard.courseSidebar("ai-fast", "en"), {
      ...createLearnerCourse(),
      chapters: [
        { id: "c2", title: "Start", position: 2, lessons: [lesson("lesson-0", "Hello", 1)] },
        { id: "c3", title: "End", position: 3, lessons: [lesson("lesson-1", "Bye", 2)] },
      ],
    });
    render(
      <QueryClientProvider client={queryClient}>
        <CourseSidebar slug="ai-fast" />
      </QueryClientProvider>,
    );

    expect(screen.getByText("1: Start")).toBeInTheDocument();
    expect(screen.getByText("2: End")).toBeInTheDocument();
    expect(screen.getByText("1. Bye")).toBeInTheDocument();
    expect(screen.queryByText("1. Hello")).not.toBeInTheDocument();
  });
});
