import { createHash } from "node:crypto";
import { afterAll, expect, it } from "@jest/globals";
import { readRunOtp } from "../../tooling/bruno-auth-codes.js";
import { cleanupRun } from "../../tooling/fixtures/cleanup.js";
import { withDatabase } from "../../tooling/fixtures/database.js";
import { recordRegisteredActor, setupRun } from "../../tooling/fixtures/fixtures.js";
import type { RunRef } from "../../tooling/fixtures/types.js";

const runA: RunRef = { runId: "623e4567-e89b-42d3-a456-426614174000", suite: "auth" };
const runB: RunRef = { runId: "723e4567-e89b-42d3-a456-426614174000", suite: "auth" };
const id = "bruno-auth-runtime-registered-user-a";

afterAll(async () => {
  await cleanupRun(runA);
  await cleanupRun(runB);
});

it("finds the account and the code of the run's own actor only", async () => {
  const { email } = (await setupRun(runA)).actors.learnerA;
  await setupRun(runB);
  await expect(recordRegisteredActor(runA, "learnerA")).rejects.toThrow("nobody signed up");
  const codeHash = createHash("sha256").update("012345").digest("hex");
  await withDatabase(async (database) => {
    await database`INSERT INTO "user" (id, name, email) VALUES (${id}, 'A', ${email})`;
    await database`INSERT INTO "EmailCode" (email, purpose, "codeHash", "expiresAt")
      VALUES (${email}, 'verify-email', ${codeHash}, now() + interval '1 day'),
             (${email}, 'sign-in', ${codeHash}, now() - interval '1 day')`;
  });

  expect(await recordRegisteredActor(runA, "learnerA")).toEqual({ id, email });
  expect(await readRunOtp(runA, "learnerA", "verify-email")).toEqual({ email, otp: "012345" });
  await expect(readRunOtp(runA, "learnerA", "sign-in")).rejects.toThrow("No code");
  await expect(readRunOtp(runA, "learnerB", "verify-email")).rejects.toThrow("No code");
  await expect(readRunOtp(runB, "learnerA", "verify-email")).rejects.toThrow("No code");
  await expect(recordRegisteredActor(runA, "learnerB")).rejects.toThrow("reserved auth learnerA");
});
