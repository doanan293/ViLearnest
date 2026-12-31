import { openTestDatabase } from "./database.ts";
import { hashPassword } from "./password.ts";
import { type Actor, type ActorName, buildRows, insertRows } from "./rows.ts";

const UUID = /^[0-9a-f]{8}-[0-9a-f]{4}-[1-8][0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/i;
const COURSES = ["published", "draft", "archived", "active", "pending", "unenrolled"];
const NAMES = [
  ...["admin", "learnerA", "learnerB", "chapterA", "chapterB", "lessonA", "lessonB"],
  ...COURSES.flatMap((name) => [`${name}Course`, `${name}Slug`]),
  ...["active", "pending", "unenrolled"].flatMap((name) => [`${name}Chapter`, `${name}Lesson`]),
];

/** What a test needs to know about its own rows. */
export type ProductFixtures = {
  scope: string;
  actors: Record<ActorName, Actor>;
  ids: Record<string, string>;
};

/** The address of a course has no capital letters. */
function fixtureId(scope: string, name: string) {
  const id = `test-${scope}-${name}`;
  return name.endsWith("Slug") ? id.toLowerCase() : id;
}

/** Names the rows of a scope without touching the database. Throws unless `scope` is a UUID. */
export function describeProductFixtures(scope: string): ProductFixtures {
  if (!UUID.test(scope)) throw new Error("The scope of fixtures must be a UUID");
  const actor = (name: ActorName): Actor => ({
    id: `test-${scope}-${name}`,
    email: `test-${scope}-${name.toLowerCase()}@example.com`,
    password: "LmsTest123!",
  });
  return {
    scope,
    actors: { admin: actor("admin"), learnerA: actor("learnerA"), learnerB: actor("learnerB") },
    ids: Object.fromEntries(NAMES.map((name) => [name, fixtureId(scope, name)])),
  };
}

/** Adds the rows of a scope to the database for tests. Lessons have no files: none exist. */
export async function setupProductFixtures(scope: string): Promise<ProductFixtures> {
  const fixtures = describeProductFixtures(scope);
  const rows = buildRows({
    ...fixtures,
    passwordHash: await hashPassword(fixtures.actors.admin.password),
    assetPrefix: `test-assets/${scope}`,
    includeArchivedEnrollments: true,
  });
  rows.Lesson = rows.Lesson.map((lesson) => ({ ...lesson, videoKey: null, thumbnailKey: null }));
  await withDatabase((database) => database.begin((transaction) => insertRows(transaction, rows)));
  return fixtures;
}

/**
 * Deletes the rows of a scope and nothing else, with accounts that a test made for an address like
 * `test-<scope>-…`. Can be repeated.
 */
export async function cleanupProductFixtures(scope: string): Promise<void> {
  const { actors, ids } = describeProductFixtures(scope);
  const courses = COURSES.map((name) => ids[`${name}Course`] ?? "");
  const users = Object.values(actors).map((actor) => actor.id);
  const addresses = `test-${scope}-%@example.com`;
  await withDatabase((database) =>
    database.begin(async (transaction) => {
      await transaction`DELETE FROM "Course" WHERE id IN ${transaction(courses)}`;
      await transaction`DELETE FROM "user" 
        WHERE id IN ${transaction(users)} OR email LIKE ${addresses}`;
      await transaction`DELETE FROM "EmailCode" WHERE email LIKE ${addresses}`;
    }),
  );
}

async function withDatabase(
  work: (database: ReturnType<typeof openTestDatabase>) => Promise<unknown>,
): Promise<void> {
  const database = openTestDatabase();
  try {
    await work(database);
  } finally {
    await database.end();
  }
}
