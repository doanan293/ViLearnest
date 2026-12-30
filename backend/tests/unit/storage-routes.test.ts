import { afterAll, beforeAll, describe, expect, it } from "@jest/globals";
import type { FastifyInstance } from "fastify";
import { build } from "../../src/build-app.js";

describe("storage routes without a session", () => {
  let app: FastifyInstance;

  beforeAll(async () => {
    app = await build();
    await app.ready();
  });

  afterAll(async () => {
    await app.close();
  });

  it("refuses to sign an upload", async () => {
    const response = await app.inject({
      method: "POST",
      url: "/api/v1/storage/presigned",
      payload: { filename: "avatar.png", contentType: "image/png" },
    });

    expect(response.statusCode).toBe(401);
    expect(response.json()).not.toHaveProperty("uploadUrl");
  });

  it("refuses to delete a file", async () => {
    const response = await app.inject({
      method: "DELETE",
      url: "/api/v1/storage/files",
      payload: { key: "uploads/anything.png" },
    });

    expect(response.statusCode).toBe(401);
  });
});
