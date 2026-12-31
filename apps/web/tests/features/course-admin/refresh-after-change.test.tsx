import { QueryClient, QueryClientProvider, useQuery } from "@tanstack/react-query";
import { act, renderHook, waitFor } from "@testing-library/react";
import type { CourseBody } from "@vilearnest/api-client";
import type { ReactNode } from "react";
import { refreshCourseCache } from "@/features/course-admin/api/refresh-course-cache";
import {
  useCreateAdminCourseMutation,
  useDeleteAdminCourseMutation,
  useEditAdminCourseMutation,
} from "@/features/course-admin/hooks/use-admin-course-mutations";
import { adminLessonQueryOptions } from "@/features/course-admin/hooks/use-admin-course-queries";
import {
  useCreateChapterMutation,
  useCreateLessonMutation,
  useDeleteChapterMutation,
  useDeleteLessonMutation,
  useReorderChaptersMutation,
  useReorderLessonsMutation,
  useUpdateLessonMutation,
} from "@/features/course-admin/hooks/use-admin-course-structure-mutations";
import { apiMock } from "../../support/api-mock";
import { createAdminCourse } from "../../support/courses";

jest.mock("@/lib/api/browser", () => ({
  browserApi: { GET: jest.fn(), POST: jest.fn(), PUT: jest.fn(), DELETE: jest.fn() },
}));
jest.mock("@/features/course-admin/api/refresh-course-cache", () => ({
  refreshCourseCache: jest.fn(),
}));

const refresh = jest.mocked(refreshCourseCache);
const saved = createAdminCourse({ id: "course-1", slug: "old" });
const body = { slug: "new" } as CourseBody;
const names = { nameEn: "New", nameVi: "Mới" };

function wrapper({ children }: { children: ReactNode }) {
  const queryClient = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  return <QueryClientProvider client={queryClient}>{children}</QueryClientProvider>;
}

type Change = { mutateAsync: (input: never) => Promise<unknown> };

async function change(useChange: () => Change, input?: unknown) {
  const { result } = renderHook(useChange, { wrapper });
  await act(async () => {
    await result.current.mutateAsync(input as never);
  });
}

beforeEach(() => {
  jest.resetAllMocks();
  apiMock.GET.mockResolvedValue(saved);
  for (const method of ["POST", "PUT", "DELETE"] as const) {
    apiMock[method].mockResolvedValue({ ...saved, slug: "new" });
  }
});

describe("what visitors see after an admin's change", () => {
  it("renews both addresses of a course that moved", async () => {
    await change(() => useEditAdminCourseMutation("course-1"), body);
    expect(refresh.mock.calls).toEqual([[["old", "new"]]]);
  });

  it("renews a course once when its address stays", async () => {
    apiMock.PUT.mockResolvedValue(saved);
    await change(() => useEditAdminCourseMutation("course-1"), { slug: "old" });
    expect(refresh.mock.calls).toEqual([[["old"]]]);
  });

  it("renews a new course, whose address may be remembered as missing", async () => {
    await change(useCreateAdminCourseMutation, body);
    expect(refresh.mock.calls).toEqual([[["new"]]]);
  });

  const changes: [string, () => Change, unknown][] = [
    ["a deleted course", () => useDeleteAdminCourseMutation("course-1"), undefined],
    ["a new chapter", () => useCreateChapterMutation("course-1"), names],
    ["a deleted chapter", () => useDeleteChapterMutation("course-1"), "chapter-1"],
    ["moved chapters", () => useReorderChaptersMutation("course-1"), []],
    ["a new lesson", () => useCreateLessonMutation("course-1", "chapter-1"), names],
    ["a saved lesson", () => useUpdateLessonMutation("course-1", "lesson-1"), names],
    ["a deleted lesson", () => useDeleteLessonMutation("course-1", "chapter-1"), "lesson-1"],
    [
      "moved lessons",
      () => useReorderLessonsMutation("course-1"),
      { chapterId: "chapter-1", items: [] },
    ],
  ];

  it.each(changes)("renews the course after %s", async (_name, useChange, input) => {
    await change(useChange, input);
    expect(refresh.mock.calls).toEqual([[["old"]]]);
  });

  it.each(changes)("renews nothing when the API refused %s", async (_name, useChange, input) => {
    for (const method of ["POST", "PUT", "DELETE"] as const) {
      apiMock[method].mockRejectedValue(new Error("refused"));
    }
    await expect(change(useChange, input)).rejects.toThrow("refused");
    expect(refresh).not.toHaveBeenCalled();
  });

  it.each(changes)("saves %s when the course cannot be loaded", async (_name, useChange, input) => {
    apiMock.GET.mockRejectedValue(new Error("offline"));
    await expect(change(useChange, input)).resolves.toBeUndefined();
    expect(refresh.mock.calls).toEqual([[[]]]);
  });

  it("counts a change as saved even when visitors do not see it yet", async () => {
    refresh.mockRejectedValue(new Error("offline"));
    await expect(change(useCreateAdminCourseMutation, body)).resolves.toBeUndefined();
  });
});

describe("files that a saved change replaced", () => {
  const deleted = () => apiMock.DELETE.mock.calls.map(([, request]) => request.body.key);

  it("deletes the old cover of a course, once the new one is saved", async () => {
    apiMock.PUT.mockResolvedValue({ ...saved, fileKey: "new.png" });
    await change(() => useEditAdminCourseMutation("course-1"), body);
    expect(deleted()).toEqual(["cover.png"]);
  });

  it("deletes the old video of a lesson and keeps its picture", async () => {
    const lesson = { id: "lesson-1", videoKey: "old.mp4", thumbnailKey: "same.png" };
    apiMock.GET.mockImplementation(async (path: string) =>
      path.includes("lessons") ? lesson : saved,
    );
    apiMock.PUT.mockResolvedValue({ ...lesson, videoKey: null });
    const { result } = renderHook(
      () => ({
        lesson: useQuery(adminLessonQueryOptions("lesson-1")).data,
        update: useUpdateLessonMutation("course-1", "lesson-1"),
      }),
      { wrapper },
    );
    await waitFor(() => expect(result.current.lesson).toEqual(lesson));

    await act(() => result.current.update.mutateAsync(names as never));

    expect(deleted()).toEqual(["old.mp4"]);
  });

  it("deletes nothing when the change was refused, and still saves when deleting fails", async () => {
    apiMock.PUT.mockRejectedValueOnce(new Error("refused"));
    const edit = () => change(() => useEditAdminCourseMutation("course-1"), body);
    await expect(edit()).rejects.toThrow("refused");
    expect(deleted()).toEqual([]);

    apiMock.PUT.mockResolvedValue({ ...saved, fileKey: "new.png" });
    apiMock.DELETE.mockRejectedValue(new Error("offline"));
    await expect(edit()).resolves.toBeUndefined();
  });
});
