import { openTestDatabase, type TestDatabase } from "@vilearnest/test-support";

/** Opens the test database for one piece of work. */
export async function withDatabase<T>(
  work: (database: ReturnType<typeof openTestDatabase>) => Promise<T>,
): Promise<T> {
  const database = openTestDatabase();
  try {
    return await work(database);
  } finally {
    await database.end();
  }
}

/** Deletes the rows of one run. */
export async function deleteOwnedRows(
  database: TestDatabase,
  { courses, users, emails }: { courses: string[]; users: string[]; emails: string[] },
) {
  await database`DELETE FROM "Course" WHERE id = ANY(${courses})`;
  await database`DELETE FROM "user" WHERE id = ANY(${users})`;
  await database`DELETE FROM "EmailCode" WHERE email = ANY(${emails})`;
}

export async function findUserByEmail(email: string) {
  const [user] = await withDatabase(
    (database) => database<{ id: string; email: string }[]>`
      SELECT id, email FROM "user" WHERE email = ${email}`,
  );
  return user;
}
