import { createHash } from "node:crypto";

import type { TestDatabase } from "./database.ts";

const CODES = 1_000_000;
const CODE_LENGTH = 6;

/** What an emailed code is for. */
export type CodePurpose = "verify-email" | "sign-in" | "reset-password";

/** Finds the code behind a hash by trying all of them, because the API stores no plain codes. */
function recoverCode(hash: string): string {
  for (let number = 0; number < CODES; number += 1) {
    const code = String(number).padStart(CODE_LENGTH, "0");
    if (createHash("sha256").update(code).digest("hex") === hash) return code;
  }
  throw new Error("The stored hash belongs to no code of six digits");
}

/** Reads the code that the API sent to an address. Throws when there is none that still works. */
export async function readEmailedCode(
  database: TestDatabase,
  email: string,
  purpose: CodePurpose,
): Promise<string> {
  const [row] = await database<{ codeHash: string }[]>`
    SELECT "codeHash" FROM "EmailCode"
    WHERE email = ${email} AND purpose = ${purpose} AND "expiresAt" > now() AT TIME ZONE 'utc'`;
  if (!row) throw new Error(`No code for ${purpose} was sent to ${email}`);
  return recoverCode(row.codeHash);
}
