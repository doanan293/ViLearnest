import { afterAll, beforeAll, describe, expect, it } from "@jest/globals";
import { eq } from "drizzle-orm";
import type { FastifyInstance } from "fastify";
import { build } from "../../backend/src/app.js";
import { client } from "../../backend/src/db/index.js";
import * as schema from "../../backend/src/db/schema.js";
import { cleanupRun, setupRun } from "../../bruno/tooling/fixtures/fixtures.js";
import type { RunFixtures, RunRef } from "../../bruno/tooling/fixtures/types.js";
import { openIntegrationDatabase } from "../helpers/integrationDatabase.js";

const ref: RunRef = { runId: "a23e4567-e89b-42d3-a456-426614174000", suite: "admin-courses" };
let app: FastifyInstance;
let fixtures: RunFixtures;
let adminCookie: string;

describe("administration deletion cascades", () => {
  beforeAll(async () => {
    fixtures = await setupRun(ref);
    app = await build();
    await app.ready();
    const login = await app.inject({
      method: "POST",
      url: "/api/auth/sign-in/email",
      headers: { "content-type": "application/json", origin: "http://localhost:3000" },
      payload: { email: fixtures.actors.admin.email, password: fixtures.actors.admin.password },
    });
    const cookies = login.headers["set-cookie"];
    const list = Array.isArray(cookies) ? cookies : [cookies];
    adminCookie = list.find((item) => item && /(?:__Secure-)?better-auth\.session_token=/.test(item))!.split(";")[0];
  });

  afterAll(async () => {
    if (app) await app.close();
    await client.end();
    await cleanupRun(ref);
  });

  it("deleting a chapter removes its lessons and progress while preserving its course sibling", async () => {
    const integration = await openIntegrationDatabase();
    try {
      await integration.db.insert(schema.lessonProgress).values({
        id: `${fixtures.ids.lessonA}-deletion-progress`,
        userId: fixtures.actors.learnerA.id,
        lessonId: fixtures.ids.lessonA,
        completed: true,
      });
    } finally {
      await integration.close();
    }

    const deleted = await app.inject({
      method: "DELETE",
      url: `/api/v1/admin/chapters/${fixtures.ids.chapterA}`,
      headers: { cookie: adminCookie },
    });
    expect(deleted.statusCode).toBe(200);
    const remaining = await app.inject({
      method: "GET",
      url: `/api/v1/admin/courses/${fixtures.ids.publishedCourse}`,
      headers: { cookie: adminCookie },
    });
    expect(remaining.json().chapter.map((chapter: { id: string }) => chapter.id)).toContain(fixtures.ids.chapterB);

    const check = await openIntegrationDatabase();
    try {
      expect(
        await check.db.select().from(schema.lesson).where(eq(schema.lesson.id, fixtures.ids.lessonA))
      ).toHaveLength(0);
      expect(
        await check.db
          .select()
          .from(schema.lessonProgress)
          .where(eq(schema.lessonProgress.lessonId, fixtures.ids.lessonA))
      ).toHaveLength(0);
      expect(
        await check.db.select().from(schema.chapter).where(eq(schema.chapter.id, fixtures.ids.chapterB))
      ).toHaveLength(1);
    } finally {
      await check.close();
    }
  });

  it("deleting a course removes descendants, enrollment and progress while preserving another course", async () => {
    const deleted = await app.inject({
      method: "DELETE",
      url: `/api/v1/admin/courses/${fixtures.ids.pendingCourse}`,
      headers: { cookie: adminCookie },
    });
    expect(deleted.statusCode).toBe(200);
    const check = await openIntegrationDatabase();
    try {
      expect(
        await check.db.select().from(schema.course).where(eq(schema.course.id, fixtures.ids.pendingCourse))
      ).toHaveLength(0);
      expect(
        await check.db.select().from(schema.chapter).where(eq(schema.chapter.id, fixtures.ids.pendingChapter))
      ).toHaveLength(0);
      expect(
        await check.db.select().from(schema.lesson).where(eq(schema.lesson.id, fixtures.ids.pendingLesson))
      ).toHaveLength(0);
      expect(
        await check.db
          .select()
          .from(schema.enrollment)
          .where(eq(schema.enrollment.courseId, fixtures.ids.pendingCourse))
      ).toHaveLength(0);
      expect(
        await check.db
          .select()
          .from(schema.lessonProgress)
          .where(eq(schema.lessonProgress.lessonId, fixtures.ids.pendingLesson))
      ).toHaveLength(0);
      expect(
        await check.db.select().from(schema.course).where(eq(schema.course.id, fixtures.ids.publishedCourse))
      ).toHaveLength(1);
    } finally {
      await check.close();
    }
  });
});
