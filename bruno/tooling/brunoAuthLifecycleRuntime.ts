import { and, eq, gt } from "drizzle-orm";
import * as schema from "../../backend/src/db/schema.js";
import { openIntegrationDatabase } from "../../tests/helpers/integrationDatabase.js";
import {
  BRUNO_AUTH_LIFECYCLE_EMAIL,
  type BrunoAuthLifecycleOtpType,
  getBrunoAuthLifecycleOtpIdentifier,
  parseBrunoAuthLifecycleOtpValue,
} from "./brunoAuthLifecycle.js";
import { readRun } from "./fixtures/fixtures.js";
import type { Actor, RunRef } from "./fixtures/types.js";

type AuthLifecycleRuntimeEnv = Record<string, string | undefined>;

const allowedTypes = new Set<BrunoAuthLifecycleOtpType>([
  "email-verification",
  "sign-in",
  "forget-password",
  "change-email",
]);
const allowedRunOtpTypes = new Set(["email-verification", "forget-password", "sign-in"]);
type RunOtpType = "email-verification" | "forget-password" | "sign-in";
type Database = typeof import("../../backend/src/db/index.js").db;

async function withDatabase<T>(operation: (database: Database) => Promise<T>): Promise<T> {
  if (process.env.TEST_DATABASE_URL) {
    const integration = await openIntegrationDatabase();
    try {
      return await operation(integration.db as Database);
    } finally {
      await integration.close();
    }
  }
  const { db } = await import("../../backend/src/db/index.js");
  return operation(db);
}

export function getBrunoAuthLifecycleOtpType(env: AuthLifecycleRuntimeEnv = process.env) {
  const value = env.BRUNO_AUTH_LIFECYCLE_OTP_TYPE?.trim() || "forget-password";
  if (!allowedTypes.has(value as BrunoAuthLifecycleOtpType)) {
    throw new Error(`BRUNO_AUTH_LIFECYCLE_OTP_TYPE must be one of ${Array.from(allowedTypes).join(", ")}`);
  }
  return value as BrunoAuthLifecycleOtpType;
}

export async function readBrunoAuthLifecycleOtp(type: BrunoAuthLifecycleOtpType) {
  const identifier = getBrunoAuthLifecycleOtpIdentifier(type);
  return withDatabase(async (database) => {
    const verification = await database.query.verification.findFirst({
      where: and(eq(schema.verification.identifier, identifier), gt(schema.verification.expiresAt, new Date())),
    });

    if (!verification) {
      throw new Error(`No unexpired Better Auth OTP found for ${identifier}`);
    }

    return parseBrunoAuthLifecycleOtpValue(verification.value);
  });
}

export async function exportBrunoAuthLifecycleOtp(type = getBrunoAuthLifecycleOtpType()) {
  const lifecycleOtp = await readBrunoAuthLifecycleOtp(type);

  return {
    lifecycleEmail: BRUNO_AUTH_LIFECYCLE_EMAIL,
    lifecycleOtp,
  };
}

export async function readRunOtp(ref: RunRef, actor: Actor, type: RunOtpType) {
  if (!allowedRunOtpTypes.has(type)) throw new Error("OTP type is not supported");
  const fixtures = await readRun(ref);
  const fixture = fixtures.actors[actor];

  return withDatabase(async (database) => {
    const user = await database.query.user.findFirst({
      where: and(eq(schema.user.id, fixture.id), eq(schema.user.email, fixture.email)),
    });
    if (!user) throw new Error("active run actor account was not found");

    const identifier = getBrunoAuthLifecycleOtpIdentifier(type, fixture.email);
    const verification = await database.query.verification.findFirst({
      where: and(eq(schema.verification.identifier, identifier), gt(schema.verification.expiresAt, new Date())),
    });
    if (!verification) throw new Error(`No unexpired Better Auth OTP found for ${identifier}`);

    return { email: fixture.email, otp: parseBrunoAuthLifecycleOtpValue(verification.value) };
  });
}
