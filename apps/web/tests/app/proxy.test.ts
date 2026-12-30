/** @jest-environment node */
import { NextRequest } from "next/server";
import { env } from "@/lib/env";
import proxy, { config } from "@/proxy";

jest.mock("next-intl/middleware", () => ({
  __esModule: true,
  default: () => () => new Response(null, { headers: { "x-page": "shown" } }),
}));
jest.mock("@/lib/env", () => ({
  env: { INTERNAL_API_URL: "http://api.internal", PROXY_SHARED_SECRET: "right" },
}));

const session = { user: { id: "1", email: "an@example.com", name: "An", image: null } };

function visit(path: string, headers: Record<string, string> = {}) {
  return proxy(new NextRequest(`https://web.test${path}`, { headers }));
}

function answerSession(answer: () => Response) {
  const fetchMock = jest.fn(async (_request: Request) => answer());
  global.fetch = fetchMock as unknown as typeof fetch;
  return fetchMock;
}

function problem(status: number, code: string) {
  return Response.json(
    { status, code, detail: "detail" },
    { status, headers: { "content-type": "application/problem+json" } },
  );
}

describe("proxy for admin pages", () => {
  it("sends a signed-out visitor to sign-in, in their language", async () => {
    answerSession(() => problem(401, "SESSION_REQUIRED"));

    const response = await visit("/vi/admin");

    expect(response.headers.get("location")).toBe("https://web.test/vi/login");
  });

  it("lets a signed-in visitor pass, checking their cookie", async () => {
    const fetchMock = answerSession(() => Response.json(session));

    const response = await visit("/vi/admin/courses", { cookie: "session=abc" });

    expect(response.headers.get("x-page")).toBe("shown");
    const request = fetchMock.mock.calls[0]?.[0];
    expect(request?.url).toBe("http://api.internal/api/v1/auth/session");
    expect(request?.headers.get("cookie")).toBe("session=abc");
  });

  it("does not call a visitor signed out when the API is down: the page shows the error", async () => {
    answerSession(() => problem(503, "DATABASE_UNAVAILABLE"));

    expect((await visit("/en/admin")).headers.get("x-page")).toBe("shown");
  });

  it("asks nothing for other pages", async () => {
    const fetchMock = answerSession(() => Response.json(session));

    await visit("/en/administrators");
    await visit("/en/courses");

    expect(fetchMock).not.toHaveBeenCalled();
  });
});

describe("proxy for the API", () => {
  it("forwards the request with the signed address of the visitor", async () => {
    const response = await visit("/api/v1/courses?locale=vi", {
      "x-forwarded-for": "203.0.113.9",
      "x-client-address": "198.51.100.1 1 forged",
    });

    expect(response.headers.get("x-middleware-rewrite")).toBe(
      "http://api.internal/api/v1/courses?locale=vi",
    );
    expect(response.headers.get("x-middleware-request-x-client-address")).toMatch(
      /^203\.0\.113\.9 \d+ [0-9a-f]{64}$/,
    );
  });

  it("drops an address that the visitor wrote", async () => {
    const response = await visit("/api/v1/courses", { "x-client-address": "198.51.100.1 1 x" });

    expect(response.headers.get("x-middleware-request-x-client-address")).toBeNull();
    expect(response.headers.get("x-middleware-override-headers")).not.toContain("x-client-address");
  });

  it("covers the API and social sign-in, but not the web's own avatar route", () => {
    expect(config.matcher).toContain("/api/v1/:path*");
    expect(config.matcher).toContain("/api/auth/:path*");
    const pages = new RegExp(`^${config.matcher[2]}$`);
    expect(pages.test("/api/avatar-source")).toBe(false);
    expect(pages.test("/vi/admin")).toBe(true);
  });

  it("forwards nothing when the browser calls the API itself", async () => {
    const setting = env as { INTERNAL_API_URL?: string | undefined };
    setting.INTERNAL_API_URL = undefined;

    const response = await visit("/api/v1/courses");

    expect(response.headers.get("x-middleware-rewrite")).toBeNull();
    setting.INTERNAL_API_URL = "http://api.internal";
  });
});
