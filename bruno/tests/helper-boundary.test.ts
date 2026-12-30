import { afterEach, describe, expect, it } from "@jest/globals";
import { buildHelperServer } from "../tooling/server.js";

describe("standalone fixture helper boundary", () => {
  const originalEnabled = process.env.BRUNO_DESKTOP_HELPERS_ENABLED;
  const originalDatabase = process.env.TEST_DATABASE_URL;
  const originalToken = process.env.BRUNO_DESKTOP_HELPER_TOKEN;

  afterEach(() => {
    if (originalDatabase === undefined) delete process.env.TEST_DATABASE_URL;
    else process.env.TEST_DATABASE_URL = originalDatabase;
    if (originalEnabled === undefined) delete process.env.BRUNO_DESKTOP_HELPERS_ENABLED;
    else process.env.BRUNO_DESKTOP_HELPERS_ENABLED = originalEnabled;
    if (originalToken === undefined) delete process.env.BRUNO_DESKTOP_HELPER_TOKEN;
    else process.env.BRUNO_DESKTOP_HELPER_TOKEN = originalToken;
  });

  it("requires explicit activation and authentication on the separate helper", async () => {
    delete process.env.BRUNO_DESKTOP_HELPERS_ENABLED;
    await expect(buildHelperServer()).rejects.toThrow("Enable the standalone helper explicitly");
    process.env.BRUNO_DESKTOP_HELPERS_ENABLED = "true";
    process.env.BRUNO_DESKTOP_HELPER_TOKEN = "boundary-local-token";
    process.env.TEST_DATABASE_URL = "postgres://localhost/live";
    await expect(buildHelperServer()).rejects.toThrow("TEST_DATABASE_URL");
    process.env.TEST_DATABASE_URL = "postgres://localhost/any_test";
    const helper = await buildHelperServer();
    try {
      const response = await helper.inject({
        method: "POST",
        url: "/api/v1/bruno-desktop/runs/setup",
        payload: { runId: "123e4567-e89b-42d3-a456-426614174000", suite: "profile" },
      });
      expect(response.statusCode).toBe(403);
    } finally {
      await helper.close();
    }
  });
});
