/** @jest-environment node */
import { ApiError } from "@vilearnest/api-client";
import { getAllCourses } from "@/features/courses/api/get-all-courses";
import { getIndividualCourse } from "@/features/courses/api/get-course";
import { adminGetDashboardStats } from "@/features/dashboard/api/admin-get-dashboard-stats";
import { getCourseSidebarData } from "@/features/learning/api/get-course-sidebar-data";
import { getEnrolledCourses } from "@/features/learning/api/get-enrolled-courses";
import { getLessonContent } from "@/features/learning/api/get-lesson-content";

jest.mock("next/headers", () => ({ headers: async () => new Headers() }));
jest.mock("next/navigation", () => ({
  notFound: () => {
    throw new Error("404 page");
  },
}));
jest.mock("next-intl/server", () => ({ getLocale: async () => "vi" }));
jest.mock("@/i18n/navigation", () => ({ redirect: jest.fn() }));

const fetchMock = jest.fn();
global.fetch = fetchMock;

function answer(status: number, code: string) {
  fetchMock.mockImplementation(async () =>
    Response.json(
      { status, code, detail: "detail" },
      { status, headers: { "content-type": "application/problem+json" } },
    ),
  );
}

describe("loading courses on the server", () => {
  const loaders = {
    getAllCourses: () => getAllCourses("vi"),
    getIndividualCourse: () => getIndividualCourse("ai", "vi"),
    getCourseSidebarData: () => getCourseSidebarData("ai", "vi"),
    getEnrolledCourses: () => getEnrolledCourses("vi"),
    getLessonContent: () => getLessonContent("lesson-1", "vi"),
    adminGetDashboardStats,
  };

  it.each(Object.entries(loaders))(
    "%s throws when the API fails, instead of made-up or empty data",
    async (_name, load) => {
      answer(503, "DATABASE_UNAVAILABLE");
      await expect(load()).rejects.toBeInstanceOf(ApiError);

      fetchMock.mockRejectedValue(new TypeError("fetch failed"));
      await expect(load()).rejects.toBeInstanceOf(ApiError);
    },
  );

  it("shows the 404 page for a course that does not exist", async () => {
    answer(404, "COURSE_NOT_FOUND");
    await expect(getIndividualCourse("missing", "vi")).rejects.toThrow("404 page");
  });
});
