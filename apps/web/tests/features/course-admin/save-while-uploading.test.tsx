import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { act, fireEvent, render, screen } from "@testing-library/react";
import type { ReactNode } from "react";
import { CourseForm } from "@/features/course-admin/components/CourseForm";
import { LessonForm } from "@/features/course-admin/components/LessonForm";
import { EnglishTexts } from "../../support/intl";

const mockUpload = jest.fn();

jest.mock("next/image", () => ({ __esModule: true, default: () => <span /> }));
jest.mock("sonner", () => ({ toast: { error: jest.fn(), success: jest.fn() } }));
jest.mock("@/features/course-admin/lib/refresh-public-course", () => ({}));
jest.mock("@/lib/api/browser");
jest.mock("@/i18n/navigation", () => ({
  Link: ({ children, href }: { children: ReactNode; href: string }) => (
    <a href={href}>{children}</a>
  ),
}));
jest.mock("@/features/course-admin/components/editor/Editor", () => ({
  RichTextEditor: () => null,
}));
jest.mock("@/hooks/use-file-upload-mutations", () => ({
  useFileUploadMutation: () => ({ mutateAsync: mockUpload }),
  useDeleteFileMutation: () => ({ mutateAsync: jest.fn() }),
}));

const texts = {
  titleEn: "Title",
  titleVi: null,
  descriptionEn: null,
  descriptionVi: null,
};
const lesson = { id: "l", title: "Title", ...texts, videoKey: null, thumbnailKey: null } as never;
const courseForm = (
  <CourseForm
    defaultValues={{ titleEn: "Title", titleVi: "" }}
    isPending={false}
    label="Save"
    pendingLabel="Saving"
    onSubmit={jest.fn()}
  />
);

describe("saving while a file is on its way", () => {
  beforeEach(() => {
    URL.createObjectURL = () => "blob:preview";
    URL.revokeObjectURL = jest.fn();
  });

  it.each([
    ["course", courseForm, "Save"],
    ["lesson", <LessonForm key="l" data={lesson} courseId="c" />, "Save Lesson"],
  ])("waits until the upload of a %s ends, well or badly", async (_name, form, label) => {
    const { container } = render(
      <QueryClientProvider client={new QueryClient()}>
        <EnglishTexts>{form}</EnglishTexts>
      </QueryClientProvider>,
    );
    const choose = () => {
      const input = container.querySelector("input[type=file]") as HTMLInputElement;
      const file = new File(["x"], "cover.png", { type: "image/png" });
      fireEvent.change(input, { target: { files: [file] } });
    };
    const save = await screen.findByRole("button", { name: label });
    expect(save).toBeEnabled();

    let fail: () => void = jest.fn();
    mockUpload.mockReturnValueOnce(
      new Promise((_resolve, reject) => {
        fail = () => reject(new Error("network"));
      }),
    );
    choose();
    expect(await screen.findByRole("button", { name: "Waiting for the file..." })).toBeDisabled();
    await act(async () => fail());
    expect(await screen.findByRole("button", { name: label })).toBeEnabled();

    let finish: () => void = jest.fn();
    mockUpload.mockReturnValueOnce(
      new Promise((resolve) => {
        finish = () => resolve({ key: "k" });
      }),
    );
    choose();
    expect(await screen.findByRole("button", { name: "Waiting for the file..." })).toBeDisabled();
    await act(async () => finish());
    expect(await screen.findByRole("button", { name: label })).toBeEnabled();
  });
});
