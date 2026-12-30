import { describe, expect, it, jest } from "@jest/globals";

import { type ApiClientOptions, ApiError, createApiClient } from "../src/index";

const problem = {
  type: "about:blank",
  title: "Not Found",
  status: 404,
  detail: "Course not found",
  code: "COURSE_NOT_FOUND",
};

function answer(body: string | null, status: number, contentType = "application/json"): Response {
  return new Response(body, { status, headers: { "content-type": contentType } });
}

function setUp(reply: () => Response | Promise<Response>, options?: Partial<ApiClientOptions>) {
  const fetch = jest.fn(async (_: Request) => reply());
  const client = createApiClient({ baseUrl: "https://api.example", fetch, ...options });
  const sent = () => {
    const request = fetch.mock.calls[0]?.[0];
    if (!request) throw new Error("nothing was sent");
    return request;
  };
  return { client, sent };
}

async function failure(call: Promise<unknown>): Promise<unknown> {
  return call.then(
    () => {
      throw new Error("the call worked");
    },
    (error: unknown) => error,
  );
}

const bySlug = "/api/v1/courses/by-slug/{slug}";

describe("createApiClient", () => {
  it("returns the data and encodes values in the address", async () => {
    const { client, sent } = setUp(() => answer('{"slug":"a/b ?"}', 200));
    const course = await client.GET(bySlug, {
      params: { path: { slug: "a/b ?" }, query: { locale: "vi" } },
    });
    expect(course.slug).toBe("a/b ?");
    expect(sent().url).toBe("https://api.example/api/v1/courses/by-slug/a%2Fb%20%3F?locale=vi");
  });

  it("sends JSON and resolves to undefined without content", async () => {
    const { client, sent } = setUp(() => new Response(null, { status: 204 }));
    const result: undefined = await client.POST("/api/v1/enrollments/confirm", {
      body: { sessionId: "cs_1" },
    });
    expect(result).toBeUndefined();
    expect(sent().method).toBe("POST");
    expect(sent().headers.get("content-type")).toBe("application/json");
    expect(await sent().json()).toEqual({ sessionId: "cs_1" });
  });

  it("turns a problem into an ApiError with its code", async () => {
    const reply = () => answer(JSON.stringify(problem), 404, "application/problem+json");
    const error = await failure(setUp(reply).client.GET("/api/v1/profile/me"));
    expect(error).toBeInstanceOf(ApiError);
    expect(error).toMatchObject({
      status: 404,
      code: "COURSE_NOT_FOUND",
      detail: "Course not found",
    });
  });

  it.each([
    ["the page of a proxy", 502, "<html>Bad gateway</html>", "text/html"],
    ["an empty answer", 500, null, "application/json"],
    ["JSON of something else", 400, '{"error":"no"}', "application/json"],
    ["a page in place of data", 200, "<html>Sign in to the wifi</html>", "text/html"],
  ])("does not know %s", async (_, status, body, contentType) => {
    const { client } = setUp(() => answer(body, status, contentType));
    const error = await failure(client.GET("/api/v1/profile/me"));
    expect(error).toMatchObject({ name: "ApiError", status, code: "UNKNOWN_ERROR" });
  });

  it("names a lost connection and keeps its cause", async () => {
    const cause = new TypeError("fetch failed");
    const { client } = setUp(() => Promise.reject(cause));
    const error = await failure(client.GET("/api/v1/profile/me"));
    expect(error).toMatchObject({ status: 0, code: "NETWORK_ERROR", cause });
  });

  it("leaves an abort and errors of the framework alone", async () => {
    for (const thrown of [new DOMException("stop", "AbortError"), new Error("NEXT_DYNAMIC")]) {
      const { client } = setUp(() => Promise.reject(thrown));
      expect(await failure(client.GET("/api/v1/profile/me"))).toBe(thrown);
    }
    const { client } = setUp(() => answer("{}", 200), {
      getHeaders: () => {
        throw new Error("NEXT_DYNAMIC");
      },
    });
    expect(await failure(client.GET("/api/v1/profile/me"))).not.toBeInstanceOf(ApiError);
  });

  it("sends credentials and asks for headers at every call", async () => {
    const getHeaders = jest.fn(async () => ({ cookie: "session=1" }));
    const { client, sent } = setUp(() => answer("{}", 200), {
      credentials: "include",
      getHeaders,
    });
    await client.GET("/api/v1/profile/me");
    await client.GET("/api/v1/profile/me");
    expect(sent().credentials).toBe("include");
    expect(sent().headers.get("cookie")).toBe("session=1");
    expect(getHeaders).toHaveBeenCalledTimes(2);
  });

  it("accepts only calls that the API has", () => {
    const { client } = setUp(() => answer("{}", 200));
    const wrong = [
      // @ts-expect-error there is no such address
      () => client.GET("/api/v1/nothing"),
      // @ts-expect-error this address has no DELETE
      () => client.DELETE("/api/v1/profile/me"),
      // @ts-expect-error the slug is missing
      () => client.GET(bySlug),
      // @ts-expect-error the body has another form
      () => client.POST("/api/v1/enrollments/confirm", { body: { id: "cs_1" } }),
    ];
    expect(wrong).toHaveLength(4);
  });
});
