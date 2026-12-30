import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import type { ReactNode } from "react";
import { AdminCourseCard } from "@/features/course-admin/components/AdminCourseCard";
import { ChapterCard } from "@/features/course-admin/components/ChapterCard";
import { CourseForm } from "@/features/course-admin/components/CourseForm";
import { Menubar } from "@/features/course-admin/components/editor/Menubar";
import { createCourseSummary } from "../../support/courses";
import { EnglishTexts } from "../../support/intl";

jest.mock("@/features/course-admin/lib/refresh-public-course", () => ({}));
jest.mock("@/lib/api/browser");
jest.mock("@/i18n/navigation", () => ({
  Link: ({ children, href }: { children: ReactNode; href: string }) => (
    <a href={href}>{children}</a>
  ),
}));
jest.mock("@/features/course-admin/components/uploader/Uploader", () => ({
  Uploader: () => <span>uploader</span>,
}));
jest.mock("@/features/course-admin/components/editor/Editor", () => ({
  RichTextEditor: () => null,
}));

function show(page: ReactNode) {
  render(
    <QueryClientProvider client={new QueryClient()}>
      <EnglishTexts>{page}</EnglishTexts>
    </QueryClientProvider>,
  );
}

const course = {
  titleEn: "AI Fast",
  titleVi: "",
  smallDescriptionEn: "x".repeat(201),
  smallDescriptionVi: "",
  descriptionEn: "",
  descriptionVi: "",
  slug: "a",
  fileKey: "",
  price: 0,
  duration: 1,
  level: "Beginner",
  category: "" as never,
  status: "Draft",
} as const;

it("says what is missing at every field of a course", async () => {
  const onSubmit = jest.fn();
  show(
    <CourseForm
      defaultValues={course}
      isPending={false}
      label="Save"
      pendingLabel="Saving"
      onSubmit={onSubmit}
    />,
  );

  await userEvent.click(screen.getByRole("button", { name: "Save" }));

  for (const text of [
    "File is required",
    "Must be at most 200 characters",
    "Must be at least 3 characters",
    "This is required",
  ]) {
    expect(await screen.findByText(text)).toBeInTheDocument();
  }
  expect(onSubmit).not.toHaveBeenCalled();
});

it("names every button of the course editor", () => {
  const editor = {
    isActive: () => false,
    can: () => ({ undo: () => true, redo: () => true }),
  };
  const lessons = [{ id: "l", title: "Intro", order: 1 }];
  show(
    <>
      <ChapterCard
        courseId="c"
        chapter={{ id: "h", title: "Basics", order: 1, isOpen: true, lessons } as never}
        listeners={undefined}
        onToggle={jest.fn()}
      />
      <AdminCourseCard data={{ ...createCourseSummary(), status: "Draft" } as never} />
      <Menubar editor={editor as never} />
    </>,
  );

  const names = screen.getAllByRole("button").map((button) => {
    expect(button).toHaveAccessibleName();
    return button.getAttribute("aria-label");
  });
  expect(names).toEqual(
    expect.arrayContaining([
      "Delete the lesson Intro",
      "Delete the chapter Basics",
      "Bold",
      "Undo",
    ]),
  );
});
