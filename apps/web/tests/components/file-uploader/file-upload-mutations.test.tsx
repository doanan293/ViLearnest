import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { renderHook } from "@testing-library/react";
import type { ReactNode } from "react";
import {
  useDeleteFileMutation,
  useFileUploadMutation,
} from "@/components/file-uploader/use-file-upload-mutations";
import { apiMock } from "../../support/api-mock";

jest.mock("@/lib/api/browser");

const MEGABYTE = 1024 * 1024;

/** Stands in for the browser's request to the file storage. */
class FakeStorageRequest {
  static status = 200;
  static sent: unknown[] = [];
  upload: { onprogress?: (event: object) => void } = {};
  status = 0;
  onload = () => {};
  open(...target: unknown[]) {
    FakeStorageRequest.sent.push(target);
  }
  setRequestHeader(...header: unknown[]) {
    FakeStorageRequest.sent.push(header);
  }
  send(file: unknown) {
    FakeStorageRequest.sent.push(file);
    this.upload.onprogress?.({ lengthComputable: true, loaded: 1, total: 2 });
    this.status = FakeStorageRequest.status;
    this.onload();
  }
}

function wrapper({ children }: { children: ReactNode }) {
  return <QueryClientProvider client={new QueryClient()}>{children}</QueryClientProvider>;
}

function fileOf(size: number, name: string, type: string) {
  const file = new File(["x"], name, { type });
  Object.defineProperty(file, "size", { value: size });
  return file;
}

function upload(input: Parameters<ReturnType<typeof useFileUploadMutation>["mutateAsync"]>[0]) {
  return renderHook(() => useFileUploadMutation(), { wrapper }).result.current.mutateAsync(input);
}

describe("file upload mutation hooks", () => {
  beforeEach(() => {
    jest.clearAllMocks();
    FakeStorageRequest.status = 200;
    FakeStorageRequest.sent = [];
    global.XMLHttpRequest = FakeStorageRequest as unknown as typeof XMLHttpRequest;
    apiMock.POST.mockResolvedValue({ uploadUrl: "https://storage.test/file", key: "key.png" });
  });

  it("says what the file is for and how big it is, then sends it to the storage", async () => {
    const file = fileOf(5 * MEGABYTE, "me.png", "image/png");
    const onProgress = jest.fn();

    await expect(
      upload({ file, purpose: "avatar", userId: "user-1", onProgress }),
    ).resolves.toEqual({ key: "key.png" });

    expect(apiMock.POST).toHaveBeenCalledWith("/api/v1/storage/uploads", {
      body: {
        purpose: "avatar",
        userId: "user-1",
        filename: "me.png",
        contentType: "image/png",
        size: 5 * MEGABYTE,
      },
    });
    expect(FakeStorageRequest.sent).toEqual([
      ["PUT", "https://storage.test/file"],
      ["Content-Type", "image/png"],
      file,
    ]);
    expect(onProgress).toHaveBeenCalledWith(50);
  });

  it.each([
    fileOf(5 * MEGABYTE + 1, "big.png", "image/png"),
    fileOf(5000 * MEGABYTE + 1, "big.mp4", "video/mp4"),
  ])("refuses $name before asking the API", async (file) => {
    await expect(upload({ file, purpose: "course-media" })).rejects.toMatchObject({
      code: "FILE_TOO_LARGE",
    });
    expect(apiMock.POST).not.toHaveBeenCalled();
  });

  it("fails when the storage refuses the file", async () => {
    FakeStorageRequest.status = 403;

    await expect(
      upload({ file: fileOf(1, "a.png", "image/png"), purpose: "avatar" }),
    ).rejects.toMatchObject({ code: "STORAGE_UNAVAILABLE" });
  });

  it("deletes files through the shared mutation", async () => {
    const { result } = renderHook(() => useDeleteFileMutation(), { wrapper });

    await result.current.mutateAsync("uploads/file.png");

    expect(apiMock.DELETE).toHaveBeenCalledWith("/api/v1/storage/files", {
      body: { key: "uploads/file.png" },
    });
  });
});
