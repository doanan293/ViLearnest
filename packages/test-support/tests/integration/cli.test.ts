import { spawnSync } from "node:child_process";
import { createHash, randomUUID } from "node:crypto";
import { fileURLToPath } from "node:url";
import { expect, it } from "@jest/globals";

import {
  cleanupProductFixtures,
  openTestDatabase,
  readEmailedCode,
  setupProductFixtures,
} from "../../src/index.ts";

const cli = fileURLToPath(new URL("../../src/cli.ts", import.meta.url));

function run(action: string, scope: string, env: NodeJS.ProcessEnv = process.env) {
  return spawnSync(process.execPath, [cli, action, "--scope", scope], { env, encoding: "utf8" });
}

it("adds the rows of a scope and deletes only those, twice", async () => {
  const [scope, other] = [randomUUID(), randomUUID()];
  const database = openTestDatabase();
  const users = async (of: string) =>
    (await database`SELECT id FROM "user" WHERE id LIKE ${`test-${of}-%`}`).length;
  try {
    await setupProductFixtures(other);
    const { stdout, status } = run("setup", scope);
    expect(status).toBe(0);
    const { ids } = JSON.parse(stdout);
    const lessons = await database`SELECT "videoKey" FROM "Lesson" WHERE id = ${ids.activeLesson}`;
    expect([...lessons]).toEqual([{ videoKey: null }]);
    expect(await users(scope)).toBe(3);
    expect([run("cleanup", scope).status, run("cleanup", scope).status]).toEqual([0, 0]);
    expect([await users(scope), await users(other)]).toEqual([0, 3]);
  } finally {
    await cleanupProductFixtures(scope);
    await cleanupProductFixtures(other);
    await database.end();
  }
});

it("refuses a wrong scope, action or database", () => {
  const { TEST_DATABASE_URL: _, ...env } = process.env;
  expect(run("setup", "not-a-uuid").status).toBe(1);
  expect(run("drop", randomUUID()).status).toBe(1);
  expect(run("setup", randomUUID(), env).status).toBe(1);
});

it("reads an emailed code and cleans up what a test signed up", async () => {
  const scope = randomUUID();
  const email = `test-${scope}-new@example.com`;
  const database = openTestDatabase();
  try {
    await expect(readEmailedCode(database, email, "verify-email")).rejects.toThrow("No code");
    await database`
      INSERT INTO "EmailCode" (email, purpose, "codeHash", "expiresAt")
      VALUES (${email}, 'verify-email',
        ${createHash("sha256").update("004217").digest("hex")},
        now() AT TIME ZONE 'utc' + interval '5 minutes')`;
    expect(await readEmailedCode(database, email, "verify-email")).toBe("004217");

    await cleanupProductFixtures(scope);

    await expect(readEmailedCode(database, email, "verify-email")).rejects.toThrow("No code");
  } finally {
    await cleanupProductFixtures(scope);
    await database.end();
  }
});
