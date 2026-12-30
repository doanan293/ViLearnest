import { type CodePurpose, readEmailedCode } from "@vilearnest/test-support";
import { withDatabase } from "./fixtures/database.js";
import { readRun } from "./fixtures/fixtures.js";
import type { Actor, RunRef } from "./fixtures/types.js";

export type { CodePurpose };

/** Reads the code that the API sent to an actor of an active run. */
export async function readRunOtp(ref: RunRef, actor: Actor, purpose: CodePurpose) {
  const { email } = (await readRun(ref)).actors[actor];
  const otp = await withDatabase((database) => readEmailedCode(database, email, purpose));
  return { email, otp };
}
