import postgres from "postgres";

import { requireTestDatabaseUrl } from "./env.ts";

/** A connection to PostgreSQL, or a transaction on one. */
export type TestDatabase = postgres.ISql<Record<never, never>>;

/** Opens the database for tests. Close it with `end()`. Throws like `requireTestDatabaseUrl`. */
export function openTestDatabase() {
  return postgres(requireTestDatabaseUrl(), { max: 2, onnotice: () => undefined });
}
