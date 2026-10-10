import { afterEach, describe, expect, it, jest } from "@jest/globals";
import Fastify from "fastify";
import { createBrunoDesktopRoutes } from "../src/routes/api/v1/bruno-desktop.routes.js";
import type { RunRef } from "../src/scripts/bruno/types.js";

function createDependencies() {
  return {
    token: "local-helper-token",
    resetAndSeedBrunoApi: jest.fn(async () => ({
      seededCourseId: "bruno-seeded-course",
      userEmail: "bruno.user@example.com",
    })),
    setupRun: jest.fn(async (ref: RunRef) => ({
      ref,
      actors: {},
      ids: { publishedCourse: "course-id" },
    })),
    cleanupRun: jest.fn(async () => ({ remaining: [] as string[], retained: [] as string[] })),
    assertBrunoStorageEnv: jest.fn(() => undefined),
    assertBrunoPaymentEnv: jest.fn(() => undefined),
    exportBrunoPaymentWebhookRuntime: jest.fn(async () => ({
      paymentWebhookPayload: "{}",
      paymentWebhookSignature: "t=1,v1=test",
    })),
    exportBrunoAuthLifecycleOtp: jest.fn(async () => ({
      lifecycleEmail: "bruno.lifecycle@example.com",
      lifecycleOtp: "123456",
    })),
    readRunOtp: jest.fn(async () => ({ email: "learner@example.com", otp: "123456" })),
    recordRegisteredActor: jest.fn(async (_ref: RunRef, _actor: "learnerA", userId: string) => ({
      id: userId,
      email: "learner@example.com",
    })),
    trackOwnedStorage: jest.fn(async () => undefined),
    inspectOwnedObject: jest.fn(async () => ({ exists: false as const })),
    trackRunPaymentSession: jest.fn(async (_ref: RunRef, sessionId: string) => ({
      customerId: "cus_owned",
      sessionId,
    })),
    buildRunPaymentEvent: jest.fn(async (_ref: RunRef, variant: string) => ({
      payload: `event:${variant}`,
      signature: "t=1,v1=test",
    })),
  };
}

async function buildHelperApp(dependencies: ReturnType<typeof createDependencies>) {
  const app = Fastify();
  await app.register(createBrunoDesktopRoutes(dependencies));
  await app.ready();
  return app;
}

describe("bruno desktop helper routes", () => {
  afterEach(() => {
    jest.restoreAllMocks();
  });

  it("rejects helper requests without the local token", async () => {
    const dependencies = createDependencies();
    const app = await buildHelperApp(dependencies);

    const response = await app.inject({
      method: "POST",
      url: "/seed",
    });

    expect(response.statusCode).toBe(403);
    expect(response.json()).toEqual({
      status: "error",
      message: "Bruno Desktop helper token is invalid",
    });
    expect(dependencies.resetAndSeedBrunoApi).not.toHaveBeenCalled();
    expect(dependencies.setupRun).not.toHaveBeenCalled();
    expect(dependencies.cleanupRun).not.toHaveBeenCalled();

    await app.close();
  });

  it("runs the seed helper with the local token", async () => {
    const dependencies = createDependencies();
    const app = await buildHelperApp(dependencies);

    const response = await app.inject({
      method: "POST",
      url: "/seed",
      headers: {
        "x-bruno-helper-token": "local-helper-token",
      },
    });

    expect(response.statusCode).toBe(200);
    expect(response.json()).toEqual({
      ok: true,
      seededCourseId: "bruno-seeded-course",
      userEmail: "bruno.user@example.com",
    });
    expect(dependencies.resetAndSeedBrunoApi).toHaveBeenCalledTimes(1);

    await app.close();
  });

  it("creates fixtures only for the validated owned run reference", async () => {
    const dependencies = createDependencies();
    const app = await buildHelperApp(dependencies);

    const response = await app.inject({
      method: "POST",
      url: "/runs/setup",
      headers: { "x-bruno-helper-token": "local-helper-token" },
      payload: { runId: "123e4567-e89b-42d3-a456-426614174000", suite: "profile" },
    });

    expect(response.statusCode).toBe(200);
    expect(response.json()).toMatchObject({
      ref: { runId: "123e4567-e89b-42d3-a456-426614174000", suite: "profile" },
      ids: { publishedCourse: "course-id" },
    });
    expect(dependencies.setupRun).toHaveBeenCalledWith({
      runId: "123e4567-e89b-42d3-a456-426614174000",
      suite: "profile",
    });
    expect(dependencies.resetAndSeedBrunoApi).not.toHaveBeenCalled();

    await app.close();
  });

  it("cleans only the requested validated run reference", async () => {
    const dependencies = createDependencies();
    const app = await buildHelperApp(dependencies);

    const response = await app.inject({
      method: "POST",
      url: "/runs/cleanup",
      headers: { "x-bruno-helper-token": "local-helper-token" },
      payload: { runId: "123e4567-e89b-42d3-a456-426614174000", suite: "profile" },
    });

    expect(response.statusCode).toBe(200);
    expect(response.json()).toEqual({ remaining: [], retained: [] });
    expect(dependencies.cleanupRun).toHaveBeenCalledWith({
      runId: "123e4567-e89b-42d3-a456-426614174000",
      suite: "profile",
    });

    await app.close();
  });

  it("rejects malformed run references before invoking fixture operations", async () => {
    const dependencies = createDependencies();
    const app = await buildHelperApp(dependencies);

    const response = await app.inject({
      method: "POST",
      url: "/runs/setup",
      headers: { "x-bruno-helper-token": "local-helper-token" },
      payload: { runId: "../../other-run", suite: "profile" },
    });

    expect(response.statusCode).toBe(400);
    expect(dependencies.setupRun).not.toHaveBeenCalled();

    await app.close();
  });

  it("tracks and inspects only storage objects under a validated run", async () => {
    const dependencies = createDependencies();
    const app = await buildHelperApp(dependencies);
    const payload = {
      runId: "123e4567-e89b-42d3-a456-426614174000",
      suite: "storage",
      key: "bruno-fixtures/123e4567-e89b-42d3-a456-426614174000/123e4567-e89b-42d3-a456-426614174000-file.txt",
    };

    const tracked = await app.inject({
      method: "POST",
      url: "/runs/storage/track",
      headers: { "x-bruno-helper-token": "local-helper-token" },
      payload,
    });
    const inspected = await app.inject({
      method: "POST",
      url: "/runs/storage/inspect",
      headers: { "x-bruno-helper-token": "local-helper-token" },
      payload,
    });

    expect(tracked.statusCode).toBe(200);
    expect(tracked.json()).toEqual({ tracked: true, key: payload.key });
    expect(inspected.statusCode).toBe(200);
    expect(inspected.json()).toEqual({ exists: false });
    expect(dependencies.trackOwnedStorage).toHaveBeenCalledWith(
      { runId: payload.runId, suite: "storage" },
      payload.key
    );
    expect(dependencies.inspectOwnedObject).toHaveBeenCalledWith(
      { runId: payload.runId, suite: "storage" },
      payload.key
    );

    await app.close();
  });

  it("tracks a Stripe test session and builds only enumerated run-owned webhook variants", async () => {
    const dependencies = createDependencies();
    const app = await buildHelperApp(dependencies);
    const headers = { "x-bruno-helper-token": "local-helper-token" };
    const ref = { runId: "123e4567-e89b-42d3-a456-426614174000", suite: "payment" };
    const tracked = await app.inject({
      method: "POST",
      url: "/runs/payment/track",
      headers,
      payload: { ...ref, sessionId: "cs_test_owned_session_1" },
    });
    const event = await app.inject({
      method: "POST",
      url: "/runs/payment/event",
      headers,
      payload: { ...ref, variant: "wrong-owner" },
    });
    const rejected = await app.inject({
      method: "POST",
      url: "/runs/payment/event",
      headers,
      payload: { ...ref, variant: "arbitrary" },
    });

    expect(tracked.statusCode).toBe(200);
    expect(tracked.json()).toEqual({ customerId: "cus_owned", sessionId: "cs_test_owned_session_1" });
    expect(event.statusCode).toBe(200);
    expect(event.json()).toEqual({ payload: "event:wrong-owner", signature: "t=1,v1=test" });
    expect(rejected.statusCode).toBe(400);
    expect(dependencies.trackRunPaymentSession).toHaveBeenCalledWith(ref, "cs_test_owned_session_1");
    expect(dependencies.buildRunPaymentEvent).toHaveBeenCalledWith(ref, "wrong-owner");

    await app.close();
  });

  it("runs environment checks with the local token", async () => {
    const dependencies = createDependencies();
    const app = await buildHelperApp(dependencies);

    const storageResponse = await app.inject({
      method: "GET",
      url: "/storage-env",
      headers: {
        "x-bruno-helper-token": "local-helper-token",
      },
    });
    const paymentResponse = await app.inject({
      method: "GET",
      url: "/payment-env",
      headers: {
        "x-bruno-helper-token": "local-helper-token",
      },
    });

    expect(storageResponse.statusCode).toBe(200);
    expect(storageResponse.json()).toEqual({ ok: true });
    expect(paymentResponse.statusCode).toBe(200);
    expect(paymentResponse.json()).toEqual({ ok: true });
    expect(dependencies.assertBrunoStorageEnv).toHaveBeenCalledTimes(1);
    expect(dependencies.assertBrunoPaymentEnv).toHaveBeenCalledTimes(1);

    await app.close();
  });

  it("exports payment webhook runtime variables with the local token", async () => {
    const dependencies = createDependencies();
    const app = await buildHelperApp(dependencies);

    const response = await app.inject({
      method: "POST",
      url: "/payment-webhook-runtime",
      headers: {
        "x-bruno-helper-token": "local-helper-token",
      },
    });

    expect(response.statusCode).toBe(200);
    expect(response.json()).toEqual({
      paymentWebhookPayload: "{}",
      paymentWebhookSignature: "t=1,v1=test",
    });
    expect(dependencies.exportBrunoPaymentWebhookRuntime).toHaveBeenCalledTimes(1);

    await app.close();
  });

  it("exports lifecycle OTP runtime variables for the requested type", async () => {
    const dependencies = createDependencies();
    const app = await buildHelperApp(dependencies);

    const response = await app.inject({
      method: "POST",
      url: "/auth-lifecycle-otp",
      headers: {
        "x-bruno-helper-token": "local-helper-token",
      },
      payload: {
        type: "email-verification",
      },
    });

    expect(response.statusCode).toBe(200);
    expect(response.json()).toEqual({
      lifecycleEmail: "bruno.lifecycle@example.com",
      lifecycleOtp: "123456",
    });
    expect(dependencies.exportBrunoAuthLifecycleOtp).toHaveBeenCalledWith("email-verification");

    await app.close();
  });
});
