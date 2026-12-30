import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { useForm } from "react-hook-form";
import { Form } from "@/components/ui/form";
import { CourseTextFields } from "@/features/course-admin/components/CourseTextFields";
import { type CourseSchemaType, courseSchema } from "@/features/course-admin/lib/course-schemas";
import { useFormResolver } from "@/hooks/use-form-resolver";
import { EnglishTexts } from "../../support/intl";

jest.mock("@/features/course-admin/components/editor/Editor", () => ({
  RichTextEditor: ({ field }: { field: { value: string; onChange: (value: string) => void } }) => (
    <textarea
      aria-label="description editor"
      value={field.value}
      onChange={(event) => field.onChange(event.target.value)}
    />
  ),
}));

function Harness({
  onSubmit,
  validate = false,
}: {
  onSubmit: (values: Partial<CourseSchemaType>) => void;
  validate?: boolean;
}) {
  const resolver = useFormResolver(courseSchema);
  const form = useForm<Partial<CourseSchemaType>>({
    ...(validate ? { resolver: resolver as never } : {}),
    defaultValues: {
      titleEn: "AI Fast",
      titleVi: "",
      smallDescriptionEn: "Learn fast",
      smallDescriptionVi: "",
      descriptionEn: "",
      descriptionVi: "",
      slug: "ai-fast",
      fileKey: "cover.jpg",
      price: 39,
      duration: 33,
      level: "Beginner",
      category: "Development",
      status: "Draft",
    },
  });
  return (
    <Form {...form}>
      <form onSubmit={form.handleSubmit(onSubmit)}>
        <CourseTextFields form={form as never} />
        <button type="submit">save</button>
      </form>
    </Form>
  );
}

describe("CourseTextFields", () => {
  it("keeps the English text when only the Vietnamese tab is edited", async () => {
    const onSubmit = jest.fn();
    const user = userEvent.setup();
    render(<Harness onSubmit={onSubmit} />, { wrapper: EnglishTexts });

    await user.click(screen.getByRole("tab", { name: /VI/ }));
    await user.type(screen.getByPlaceholderText("Course Title"), "AI Nhanh");
    await user.click(screen.getByRole("button", { name: "save" }));

    expect(onSubmit).toHaveBeenCalledWith(
      expect.objectContaining({
        titleEn: "AI Fast",
        titleVi: "AI Nhanh",
        smallDescriptionEn: "Learn fast",
      }),
      expect.anything(),
    );
  });

  it("generates the slug from the Vietnamese title when there is no English title", async () => {
    const user = userEvent.setup();
    render(<Harness onSubmit={jest.fn()} />, { wrapper: EnglishTexts });

    await user.clear(screen.getByPlaceholderText("Course Title"));
    await user.click(screen.getByRole("tab", { name: /VI/ }));
    await user.type(screen.getByPlaceholderText("Course Title"), "Đường đi: ưu tiên AI");
    await user.click(screen.getByRole("button", { name: /Generate Slug/ }));

    expect(screen.getByPlaceholderText("Slug")).toHaveValue("duong-di-uu-tien-ai");
  });

  it("shows the tab that holds a title error after a failed save", async () => {
    const user = userEvent.setup();
    render(<Harness onSubmit={jest.fn()} validate />, { wrapper: EnglishTexts });

    await user.clear(screen.getByPlaceholderText("Course Title"));
    await user.click(screen.getByRole("tab", { name: /VI/ }));
    await user.click(screen.getByRole("button", { name: "save" }));

    expect(await screen.findByText("Enter a title in English or Vietnamese")).toBeInTheDocument();
    expect(screen.getByRole("tab", { name: /EN/ })).toHaveAttribute("aria-selected", "true");
  });
});
