/** @jest-environment node */
import { ApiError } from "@vilearnest/api-client";
import { updateTag } from "next/cache";
import { refreshCourseCache } from "@/features/course-admin/api/refresh-course-cache";

jest.mock("next/cache", () => ({ io: async () => undefined, updateTag: jest.fn() }));
jest.mock("next/headers", () => ({ headers: async () => new Headers({ cookie: "session=abc" }) }));

const fetchMock = jest.fn();
global.fetch = fetchMock;

function answerSession(status: number, body: unknown) {
  const type = status < 400 ? "application/json" : "application/problem+json";
  fetchMock.mockImplementation(async () =>
    Response.json(body, { status, headers: { "content-type": type } }),
  );
}

beforeEach(() => jest.clearAllMocks());

describe("refreshing the courses that visitors see", () => {
  it("renews the list and each course for an admin", async () => {
    answerSession(200, { user: { role: "admin" } });

    await refreshCourseCache(["old", "new"]);

    expect(fetchMock.mock.calls[0]?.[0].headers.get("cookie")).toBe("session=abc");
    expect(jest.mocked(updateTag).mock.calls).toEqual([
      ["courses"],
      ["course:old"],
      ["course:new"],
    ]);
  });

  it("refuses everybody else", async () => {
    answerSession(200, { user: { role: "user" } });
    await expect(refreshCourseCache(["ai"])).rejects.toThrow();

    answerSession(401, { status: 401, code: "SESSION_REQUIRED", detail: "detail" });
    await expect(refreshCourseCache(["ai"])).rejects.toBeInstanceOf(ApiError);

    expect(updateTag).not.toHaveBeenCalled();
  });

  it("skips a slug that no tag can hold", async () => {
    answerSession(200, { user: { role: "admin" } });

    await refreshCourseCache(["a".repeat(250)]);

    expect(jest.mocked(updateTag).mock.calls).toEqual([["courses"]]);
  });

  it.each([[["a", "b", "c"]], [[1]], ["ai"]])(
    "refuses %j, which the app never sends",
    async (sent) => {
      answerSession(200, { user: { role: "admin" } });

      await expect(refreshCourseCache(sent as string[])).rejects.toThrow();
      expect(updateTag).not.toHaveBeenCalled();
    },
  );
});
