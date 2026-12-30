import { randomUUID } from "node:crypto";
import { afterAll, beforeAll, describe, expect, it } from "@jest/globals";
import { eq } from "drizzle-orm";
import type { FastifyInstance } from "fastify";

// Rows written by Better Auth 1.6.18. A library upgrade must keep existing sessions and passwords valid.
const SECRET = "compat-fixture-secret-not-used-anywhere-else";
const PASSWORD = "Compat-Pass-123!";
const PASSWORD_HASH =
  "da3dde717e78084a5ba2c124f34e8977:8e77d31bb92286642aefc0f1ee9a9e210b34141d54a323a162e4338c3326286c7ac8ff61d02d55bd1f3b52d9e90803c0fb5386d99459e9348455f713333b36c4";
const SESSION_TOKEN = "75Zmty914HyTMZ4rp5pISf0z2baa6akH";
const SESSION_COOKIE = `better-auth.session_token=${SESSION_TOKEN}.aVgSnPOt8oNILKq0D1jus1YbFv4F9svoSM53rN2kYns%3D`;

const userId = `auth-compat-${randomUUID()}`;
const email = `${userId}@example.com`;
let app: FastifyInstance;
let dbModule: typeof import("../../src/db/index.js");
let schema: typeof import("../../src/db/schema.js");

describe("accounts created before the Better Auth upgrade", () => {
  beforeAll(async () => {
    process.env.BETTER_AUTH_SECRET = SECRET;
    dbModule = await import("../../src/db/index.js");
    schema = await import("../../src/db/schema.js");
    const { build } = await import("../../src/build-app.js");
    app = await build();
    await dbModule.db.delete(schema.session).where(eq(schema.session.token, SESSION_TOKEN));
    await dbModule.db
      .insert(schema.user)
      .values({ id: userId, name: "Compat", email, emailVerified: true });
    await dbModule.db.insert(schema.account).values({
      id: `${userId}-credential`,
      accountId: userId,
      providerId: "credential",
      userId,
      password: PASSWORD_HASH,
    });
    await dbModule.db.insert(schema.session).values({
      id: `${userId}-session`,
      token: SESSION_TOKEN,
      userId,
      expiresAt: new Date(Date.now() + 7 * 24 * 60 * 60 * 1000),
    });
  });

  afterAll(async () => {
    await app.close();
    await dbModule.db.delete(schema.user).where(eq(schema.user.id, userId));
    await dbModule.client.end();
  });

  it("accepts the old session cookie", async () => {
    const response = await app.inject({
      method: "GET",
      url: "/api/v1/profile/me",
      headers: { cookie: SESSION_COOKIE },
    });

    expect(response.statusCode).toBe(200);
    expect(response.json()).toMatchObject({ email });
  });

  it("signs in with the old password", async () => {
    const response = await app.inject({
      method: "POST",
      url: "/api/auth/sign-in/email",
      headers: { "content-type": "application/json", origin: "http://localhost:3000" },
      payload: { email, password: PASSWORD },
    });

    expect(response.statusCode).toBe(200);
    expect(response.json().user.id).toBe(userId);
  });
});
