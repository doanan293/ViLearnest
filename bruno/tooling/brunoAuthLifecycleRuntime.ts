import { createHash } from "node:crypto";
import { readRun, withDatabase } from "./fixtures/fixtures.js";
import type { Actor, RunRef } from "./fixtures/types.js";

const CODES = 1_000_000;
const CODE_LENGTH = 6;

export type CodePurpose = "verify-email" | "sign-in" | "reset-password";

/** Finds the code behind a hash by trying all of them, because the API stores no plain codes. */
function recoverCode(hash: string): string {
  for (let number = 0; number < CODES; number += 1) {
    const code = String(number).padStart(CODE_LENGTH, "0");
    if (createHash("sha256").update(code).digest("hex") === hash) return code;
  }
  throw new Error("The stored hash belongs to no code of six digits");
}

/** Reads the code that the API sent to an actor of an active run. */
export async function readRunOtp(ref: RunRef, actor: Actor, purpose: CodePurpose) {
  const { email } = (await readRun(ref)).actors[actor];
  const [row] = await withDatabase(
    (database) => database<{ codeHash: string }[]>`
      SELECT "codeHash" FROM "EmailCode"
      WHERE email = ${email} AND purpose = ${purpose} AND "expiresAt" > now() AT TIME ZONE 'utc'`,
  );
  if (!row) throw new Error(`No code for ${purpose} was sent to ${email}`);
  return { email, otp: recoverCode(row.codeHash) };
}
