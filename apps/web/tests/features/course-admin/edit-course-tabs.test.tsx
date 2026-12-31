import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { EditCourseClient } from "@/features/course-admin/components/EditCourseClient";
import { createAdminCourse } from "../../support/courses";
import { EnglishTexts } from "../../support/intl";

jest.mock("@/features/course-admin/lib/refresh-public-course", () => ({}));
jest.mock("@/lib/api/browser", () => ({
  browserApi: { GET: async () => createAdminCourse() },
}));
jest.mock("@/i18n/navigation", () => ({ useRouter: () => ({ push: jest.fn() }) }));
jest.mock("@/features/course-admin/components/CourseStructure", () => ({
  CourseStructure: () => <p>structure</p>,
}));
jest.mock("@/features/course-admin/components/editor/Editor", () => ({
  RichTextEditor: () => null,
}));

it("keeps what was typed when the admin looks at the structure", async () => {
  const user = userEvent.setup();
  render(
    <QueryClientProvider client={new QueryClient()}>
      <EnglishTexts>
        <EditCourseClient courseId="course-1" />
      </EnglishTexts>
    </QueryClientProvider>,
  );

  const title = await screen.findByPlaceholderText("Course Title");
  await user.clear(title);
  await user.type(title, "A better title");
  await user.click(screen.getByRole("tab", { name: "Course Structure" }));
  expect(screen.getByText("structure")).toBeInTheDocument();
  await user.click(screen.getByRole("tab", { name: "Basic Info" }));

  expect(screen.getByPlaceholderText("Course Title")).toHaveValue("A better title");
});
