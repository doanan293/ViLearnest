import { afterAll, beforeAll, describe, expect, it } from "@jest/globals";
import { and, eq } from "drizzle-orm";
import { client, db } from "../../backend/src/db/index.js";
import { CourseRepository } from "../../backend/src/db/repository/courseRepository.js";
import * as schema from "../../backend/src/db/schema.js";
import { buildRunPaymentEvent } from "../../bruno/tooling/brunoPaymentRuntime.js";
import { cleanupRun, setupRun } from "../../bruno/tooling/fixtures/fixtures.js";
import { readRunManifest } from "../../bruno/tooling/fixtures/runStore.js";
import type { RunFixtures, RunRef } from "../../bruno/tooling/fixtures/types.js";

const ref: RunRef = { runId: "c23e4567-e89b-42d3-a456-426614174000", suite: "payment" };
let fixtures: RunFixtures;
let courses: CourseRepository;

describe("ownership-scoped payment activation", () => {
  beforeAll(async () => {
    if (await readRunManifest(ref))
      await cleanupRun(
        ref,
        undefined,
        async () => "deleted",
        async () => []
      );
    fixtures = await setupRun(ref);
    courses = new CourseRepository(db);
  });

  afterAll(async () => {
    await cleanupRun(
      ref,
      undefined,
      async () => "deleted",
      async () => []
    );
    await client.end();
  });

  it("builds signed payment variants only from this run's pending enrollment", async () => {
    await db
      .update(schema.user)
      .set({ stripeCustomerId: "cus_bruno_owned_payment" })
      .where(eq(schema.user.id, fixtures.actors.learnerA.id));
    const secret = "whsec_bruno_payment_test";
    const variants = await Promise.all(
      (["paid", "unpaid", "wrong-owner", "wrong-course", "missing-metadata", "unknown-enrollment"] as const).map(
        (variant) => buildRunPaymentEvent(ref, variant, { STRIPE_WEBHOOK_SECRET: secret })
      )
    );
    const events = variants.map(({ payload }) => JSON.parse(payload));

    expect(events[0].data.object).toMatchObject({
      payment_status: "paid",
      amount_total: 4900,
      customer: "cus_bruno_owned_payment",
      metadata: {
        userId: fixtures.actors.learnerA.id,
        courseId: fixtures.ids.pendingCourse,
        enrollmentId: `${fixtures.ids.pendingCourse}-enrollment-a`,
      },
    });
    expect(events[1].data.object.payment_status).toBe("unpaid");
    expect(events[2].data.object.metadata.userId).toBe(fixtures.actors.learnerB.id);
    expect(events[3].data.object.metadata.courseId).toBe(fixtures.ids.activeCourse);
    expect(events[4].data.object.metadata).toEqual({ userId: fixtures.actors.learnerA.id });
    expect(events[5].data.object.metadata.enrollmentId).toBe(`missing-${ref.runId.replaceAll("-", "")}`);
    for (const { payload, signature } of variants) {
      expect(signature).toMatch(/^t=\d+,v1=[a-f0-9]+$/);
      expect(payload).toContain(ref.runId.replaceAll("-", ""));
    }
  });

  it("rejects mismatched owner, course, amount and missing enrollment without changing pending state", async () => {
    const enrollmentId = `${fixtures.ids.pendingCourse}-enrollment-a`;

    await expect(
      courses.activateEnrollment({
        enrollmentId,
        userId: fixtures.actors.learnerB.id,
        courseId: fixtures.ids.pendingCourse,
        amountMinor: 4900,
      })
    ).rejects.toMatchObject({ statusCode: 403 });
    await expect(
      courses.activateEnrollment({
        enrollmentId,
        userId: fixtures.actors.learnerA.id,
        courseId: fixtures.ids.activeCourse,
        amountMinor: 4900,
      })
    ).rejects.toMatchObject({ statusCode: 400 });
    await expect(
      courses.activateEnrollment({
        enrollmentId,
        userId: fixtures.actors.learnerA.id,
        courseId: fixtures.ids.pendingCourse,
        amountMinor: 4800,
      })
    ).rejects.toMatchObject({ statusCode: 400 });
    await expect(
      courses.activateEnrollment({
        enrollmentId: "missing-payment-enrollment",
        userId: fixtures.actors.learnerA.id,
        courseId: fixtures.ids.pendingCourse,
        amountMinor: 4900,
      })
    ).rejects.toMatchObject({ statusCode: 404 });

    const unchanged = await db.query.enrollment.findFirst({ where: eq(schema.enrollment.id, enrollmentId) });
    expect(unchanged).toMatchObject({
      userId: fixtures.actors.learnerA.id,
      courseId: fixtures.ids.pendingCourse,
      amount: 49,
      status: "Pending",
    });
  });

  it("serializes concurrent activation and preserves owner, course and minor-unit amount on replay", async () => {
    const enrollmentId = `${fixtures.ids.pendingCourse}-enrollment-a`;
    const input = {
      enrollmentId,
      userId: fixtures.actors.learnerA.id,
      courseId: fixtures.ids.pendingCourse,
      amountMinor: 4900,
    };
    const outcomes = await Promise.all([courses.activateEnrollment(input), courses.activateEnrollment(input)]);

    expect(outcomes.sort()).toEqual(["activated", "already-active"]);
    const enrollment = await db.query.enrollment.findFirst({ where: eq(schema.enrollment.id, enrollmentId) });
    expect(enrollment).toMatchObject({
      userId: fixtures.actors.learnerA.id,
      courseId: fixtures.ids.pendingCourse,
      amount: 4900,
      status: "Active",
    });

    const rows = await db.query.enrollment.findMany({
      where: and(
        eq(schema.enrollment.userId, fixtures.actors.learnerA.id),
        eq(schema.enrollment.courseId, fixtures.ids.pendingCourse)
      ),
    });
    expect(rows).toHaveLength(1);
  });
});
