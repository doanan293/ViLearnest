/** @jest-environment node */
import { ApiError } from "@vilearnest/api-client";
import { publicApi } from "@/lib/api/public-server";
import { getServerApi, loadForPage } from "@/lib/api/server";

jest.mock("next/headers", () => ({
  headers: jest.fn(
    async () => new Headers({ cookie: "session=abc", "x-forwarded-for": "203.0.113.9" }),
  ),
}));
jest.mock("next/navigation", () => ({
  notFound: () => {
    throw new Error("404 page");
  },
}));
jest.mock("next-intl/server", () => ({ getLocale: async () => "vi" }));
jest.mock("@/i18n/navigation", () => ({
  redirect: ({ href, locale }: { href: string; locale: string }) => {
    throw new Error(`redirect to /${locale}${href}`);
  },
}));

function answer(status: number, body: unknown) {
  const type = status < 400 ? "application/json" : "application/problem+json";
  const fetchMock = jest.fn(async (_request: Request, _init?: RequestInit) =>
    Response.json(body, { status, headers: { "content-type": type } }),
  );
  global.fetch = fetchMock as typeof fetch;
  return fetchMock;
}

describe("calling the API from the server", () => {
  it("forwards the visitor's cookie and signed address, and never caches", async () => {
    const fetchMock = answer(200, []);

    const api = await getServerApi();
    await api.GET("/api/v1/enrollments", { params: { query: { locale: "vi" } } });

    const [request, init] = fetchMock.mock.calls[0] ?? [];
    expect(request?.url).toBe("http://api.test/api/v1/enrollments?locale=vi");
    expect(request?.headers.get("cookie")).toBe("session=abc");
    expect(request?.headers.get("x-client-address")).toMatch(/^203\.0\.113\.9 \d+ [0-9a-f]{64}$/);
    expect(init?.cache).toBe("no-store");
  });

  it("sends nothing about the visitor for public data", async () => {
    const fetchMock = answer(200, []);

    await publicApi.GET("/api/v1/courses");

    const request = fetchMock.mock.calls[0]?.[0];
    expect(request?.headers.get("cookie")).toBeNull();
    expect(request?.headers.get("x-client-address")).toBeNull();
  });

  it.each([
    [401, "SESSION_REQUIRED", "redirect to /vi/login"],
    [403, "ADMIN_REQUIRED", "redirect to /vi/not-admin"],
    [403, "NOT_ENROLLED", "404 page"],
    [404, "LESSON_NOT_FOUND", "404 page"],
  ])("turns %i %s into: %s", async (status, code, expected) => {
    answer(status, { status, code, detail: "detail" });

    await expect(loadForPage((api) => api.GET("/api/v1/profile/me"))).rejects.toThrow(expected);
  });

  it("throws other errors, so that the page shows its error state", async () => {
    answer(503, { status: 503, code: "DATABASE_UNAVAILABLE", detail: "detail" });

    await expect(loadForPage((api) => api.GET("/api/v1/profile/me"))).rejects.toBeInstanceOf(
      ApiError,
    );
  });
});
