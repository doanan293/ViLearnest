import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { toast } from "sonner";
import { Uploader } from "@/features/course-admin/components/uploader/Uploader";

const mockUpload = jest.fn();
const mockDelete = jest.fn();

jest.mock("next-intl", () => ({
  useTranslations: () => Object.assign((key: string) => key, { has: () => true }),
}));
jest.mock("next/image", () => ({
  __esModule: true,
  default: ({ src }: { src: string }) => <span role="img" aria-label={src} />,
}));
jest.mock("sonner", () => ({ toast: { error: jest.fn(), success: jest.fn() } }));
jest.mock("@/hooks/use-file-upload-mutations", () => ({
  useFileUploadMutation: () => ({ mutateAsync: mockUpload }),
  useDeleteFileMutation: () => ({ mutateAsync: mockDelete }),
}));

const image = (name = "cover.png") => new File(["x"], name, { type: "image/png" });

function choose(container: HTMLElement, file: File) {
  const input = container.querySelector("input");
  if (input) fireEvent.change(input, { target: { files: [file] } });
}

describe("Uploader", () => {
  const onChange = jest.fn();

  beforeEach(() => {
    jest.resetAllMocks();
    URL.createObjectURL = () => "blob:preview";
    URL.revokeObjectURL = jest.fn();
  });

  it("uploads the chosen file and reports its key", async () => {
    mockUpload.mockResolvedValue({ key: "stored-key" });
    const { container } = render(<Uploader fileTypeAccepted="image" onChange={onChange} />);

    choose(container, image());

    expect(await screen.findByRole("img")).toHaveAccessibleName("blob:preview");
    expect(onChange).toHaveBeenCalledWith("stored-key");
    expect(toast.success).toHaveBeenCalledWith("fileUploaded");
  });

  it("lets somebody choose again after an upload that failed", async () => {
    mockUpload.mockRejectedValueOnce(new Error("network")).mockResolvedValue({ key: "second" });
    const { container } = render(<Uploader fileTypeAccepted="image" onChange={onChange} />);

    choose(container, image());
    await screen.findByText(/failed/i);
    expect(onChange).not.toHaveBeenCalled();

    choose(container, image());
    await waitFor(() => expect(onChange).toHaveBeenCalledWith("second"));
  });

  it("refuses a file of another type", async () => {
    const { container } = render(<Uploader fileTypeAccepted="image" onChange={onChange} />);

    choose(container, new File(["x"], "notes.txt", { type: "text/plain" }));

    await waitFor(() => expect(toast.error).toHaveBeenCalledWith("codes.FILE_TYPE_NOT_ALLOWED"));
    expect(mockUpload).not.toHaveBeenCalled();
  });

  it("removes the saved file, and keeps it when that fails", async () => {
    mockDelete.mockRejectedValueOnce(new Error("network")).mockResolvedValue(undefined);
    render(
      <Uploader fileTypeAccepted="image" onChange={onChange} value="https://files.test/a.png" />,
    );

    await userEvent.click(screen.getByRole("button"));
    await waitFor(() => expect(screen.getByRole("button")).toBeEnabled());
    expect(screen.getByRole("img")).toHaveAccessibleName("https://files.test/a.png");
    expect(onChange).not.toHaveBeenCalled();

    await userEvent.click(screen.getByRole("button"));
    await waitFor(() => expect(onChange).toHaveBeenCalledWith(""));
    expect(mockDelete).toHaveBeenCalledWith("https://files.test/a.png");
  });
});
