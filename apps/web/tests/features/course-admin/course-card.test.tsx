import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import type { ReactNode } from "react";
import { AdminCourseCard } from "@/features/course-admin/components/AdminCourseCard";
import { ChapterCard } from "@/features/course-admin/components/ChapterCard";
import { SortableItem } from "@/features/course-admin/components/SortableItem";
import { createCourseSummary } from "../../support/courses";
import { EnglishTexts } from "../../support/intl";

jest.mock("@/features/course-admin/lib/refresh-public-course", () => ({}));
jest.mock("@/lib/api/browser");
jest.mock("@/i18n/navigation", () => ({
  Link: ({ children, href }: { children: ReactNode; href: string }) => (
    <a href={href}>{children}</a>
  ),
}));

function show(page: ReactNode) {
  return render(
    <QueryClientProvider client={new QueryClient()}>
      <EnglishTexts>{page}</EnglishTexts>
    </QueryClientProvider>,
  );
}

it.each([
  ["Published", 1],
  ["Draft", 0],
  ["Archived", 0],
] as const)("offers the public page of a %s course %i times", async (status, count) => {
  show(<AdminCourseCard data={{ ...createCourseSummary(), status } as never} />);

  await userEvent.click(screen.getByRole("button", { name: /AI Fast/ }));

  expect(await screen.findByText("Delete Course")).toBeInTheDocument();
  expect(screen.queryAllByText("Preview")).toHaveLength(count);
});

it("lets a finger scroll the structure, except on the handle", () => {
  const lessons = [{ id: "l", title: "Intro", order: 1 }];
  const { container } = show(
    <SortableItem id="h" data={{ type: "chapter" }}>
      {(listeners) => (
        <ChapterCard
          courseId="c"
          chapter={{ id: "h", title: "Basics", order: 1, isOpen: true, lessons } as never}
          listeners={listeners}
          onToggle={jest.fn()}
        />
      )}
    </SortableItem>,
  );

  const handles = [/Move Basics/, /Move Intro/].map((name) => screen.getByRole("button", { name }));
  expect([...container.querySelectorAll(".touch-none")]).toEqual(handles);
});
