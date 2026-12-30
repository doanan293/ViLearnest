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
