/** @jest-environment node */
import { ApiError } from "@vilearnest/api-client";
import { cacheLife, cacheTag } from "next/cache";
import { getPublicCourse, getPublishedCourses } from "@/features/courses/api/cached-courses";

jest.mock("next/cache", () => ({ cacheLife: jest.fn(), cacheTag: jest.fn() }));

const FIVE_MINUTES = 300;
const TAG_LIMIT = 256;
const longestSlug = "a".repeat(TAG_LIMIT - "course:".length);
const fetchMock = jest.fn();
global.fetch = fetchMock;

function answer(status: number, body: unknown) {
  const type = status < 400 ? "application/json" : "application/problem+json";
  fetchMock.mockImplementation(async () =>
    Response.json(body, { status, headers: { "content-type": type } }),
  );
}

const problem = (status: number, code: string) => ({ status, code, detail: "detail" });

beforeEach(() => jest.clearAllMocks());

describe("courses kept for every visitor", () => {
  it("tags the list, and keeps it for five minutes at most", async () => {
    answer(200, [{ slug: "ai" }]);

    expect(await getPublishedCourses("vi")).toEqual([{ slug: "ai" }]);

    expect(fetchMock.mock.calls[0]?.[0].url).toBe("http://api.test/api/v1/courses?locale=vi");
    expect(cacheTag).toHaveBeenCalledWith("courses");
    expect(cacheLife).toHaveBeenCalledWith({
      stale: FIVE_MINUTES,
      revalidate: 60,
      expire: FIVE_MINUTES,
    });
  });

  it("tags a course with its slug", async () => {
    answer(200, { slug: "ai" });

    expect(await getPublicCourse("ai", "en")).toEqual({ ok: true, course: { slug: "ai" } });

    expect(fetchMock.mock.calls[0]?.[0].url).toBe(
      "http://api.test/api/v1/courses/by-slug/ai?locale=en",
    );
    expect(cacheTag).toHaveBeenCalledWith("course:ai");
  });

  it("remembers that a course does not exist", async () => {
    answer(404, problem(404, "COURSE_NOT_FOUND"));

    expect(await getPublicCourse("none", "vi")).toEqual({ ok: false, code: "COURSE_NOT_FOUND" });
    expect(cacheTag).toHaveBeenCalledWith("course:none");
  });

  it("throws when the API fails, so that a failure is never kept", async () => {
    answer(503, problem(503, "DATABASE_UNAVAILABLE"));
    await expect(getPublishedCourses("vi")).rejects.toBeInstanceOf(ApiError);
    await expect(getPublicCourse("ai", "vi")).rejects.toBeInstanceOf(ApiError);

    fetchMock.mockRejectedValue(new TypeError("fetch failed"));
    await expect(getPublishedCourses("vi")).rejects.toBeInstanceOf(ApiError);
    await expect(getPublicCourse("ai", "vi")).rejects.toBeInstanceOf(ApiError);
  });

  it("answers for a slug that no tag can hold without asking the API", async () => {
    answer(200, { slug: "long" });

    expect(await getPublicCourse(longestSlug, "vi")).toMatchObject({ ok: true });
    expect(fetchMock).toHaveBeenCalledTimes(1);
    expect(await getPublicCourse(`${longestSlug}a`, "vi")).toEqual({
      ok: false,
      code: "COURSE_NOT_FOUND",
    });
    expect(fetchMock).toHaveBeenCalledTimes(1);
  });
});
