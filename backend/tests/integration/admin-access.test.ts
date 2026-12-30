import { randomUUID } from "node:crypto";
import { afterAll, beforeAll, describe, expect, it } from "@jest/globals";
import type { FastifyInstance, InjectOptions } from "fastify";
import { build } from "../../src/build-app.js";
import { client } from "../../src/db/index.js";
import {
  cleanupProductFixtures,
  type ProductFixtures,
  setupProductFixtures,
} from "../support/productFixtures.js";

const PREFIX = "/api/v1/admin";
const course = {
  titleEn: "Access check",
  fileKey: "uploads/access.png",
  price: 0,
  duration: 1,
  level: "Beginner",
  category: "Testing",
  slug: `access-check-${randomUUID()}`,
  status: "Draft",
};
const order = { items: [{ id: "missing", position: 1 }] };

// Bodies must be valid, because validation answers before the session check does.
const BODIES: Record<string, object> = {
  "POST /courses": course,
  "PUT /courses/:id": course,
  "POST /courses/:courseId/chapters": { nameEn: "Chapter" },
  "POST /chapters/reorder": order,
  "POST /chapters/:chapterId/lessons": { nameEn: "Lesson" },
  "PUT /lessons/:lessonId": { nameEn: "Lesson" },
  "POST /lessons/reorder": order,
  "PUT /users/:userId/profile": { name: "Someone" },
};

let app: FastifyInstance;
let fixtures: ProductFixtures;
let learnerCookie: string;
const routes: string[] = [];

function request(route: string, headers: Record<string, string>) {
  const [method, path] = route.split(" ") as [InjectOptions["method"], string];
  return app.inject({
    method,
    url: `${PREFIX}${path.replace(/:\w+/g, "missing")}`,
    headers,
    payload: BODIES[route],
  });
}

async function statuses(headers: Record<string, string>) {
  const entries: Array<[string, number]> = [];
  for (const route of routes) entries.push([route, (await request(route, headers)).statusCode]);
  return Object.fromEntries(entries);
}

const everyRouteAnswers = (status: number) =>
  Object.fromEntries(routes.map((route) => [route, status]));

describe("admin routes", () => {
  beforeAll(async () => {
    fixtures = await setupProductFixtures(randomUUID());
    app = await build(
      {},
      {
        onRoute({ method, url }) {
          if (!url.startsWith(`${PREFIX}/`)) return;
          const path = url.slice(PREFIX.length).replace(/\/$/, "");
          for (const verb of [method].flat()) {
            const route = `${verb} ${path}`;
            if (verb !== "HEAD" && !routes.includes(route)) routes.push(route);
          }
        },
      },
    );
    await app.ready();
    const response = await app.inject({
      method: "POST",
      url: "/api/auth/sign-in/email",
      headers: { "content-type": "application/json", origin: "http://localhost:3000" },
      payload: {
        email: fixtures.actors.learnerA.email,
        password: fixtures.actors.learnerA.password,
      },
    });
    learnerCookie = [response.headers["set-cookie"] ?? []]
      .flat()
      .map((cookie) => cookie.split(";")[0])
      .join("; ");
  });

  afterAll(async () => {
    await app.close();
    try {
      if (fixtures) await cleanupProductFixtures(fixtures);
    } finally {
      await client.end();
    }
  });

  it("covers every registered admin route", () => {
    expect(routes.length).toBeGreaterThanOrEqual(17);
    expect(routes).toEqual(expect.arrayContaining(Object.keys(BODIES)));
  });

  it("answers 401 without a session", async () => {
    expect(await statuses({})).toEqual(everyRouteAnswers(401));
  });

  it("answers 403 to a learner", async () => {
    const profile = await app.inject({
      method: "GET",
      url: "/api/v1/profile/me",
      headers: { cookie: learnerCookie },
    });
    expect(profile.statusCode).toBe(200);
    expect(await statuses({ cookie: learnerCookie })).toEqual(everyRouteAnswers(403));
  });
});
