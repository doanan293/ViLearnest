import {
  buildRows,
  hashPassword,
  insertRows,
  openTestDatabase,
  type TestDatabase,
} from "@vilearnest/test-support";
import { getBrunoPassword } from "./content.js";
import { readRunManifest, updateRunManifest, withRunLock, writeRunManifest } from "./runStore.js";
import { assertOwnedStorageKey, deleteOwnedObject } from "./storageProbe.js";
import type {
  Actor,
  ActorFixture,
  OwnedResource,
  RunFixtures,
  RunManifest,
  RunRef,
} from "./types.js";

const actorOrder: Actor[] = ["admin", "learnerA", "learnerB"];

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

async function deleteOwnedRows(
  database: TestDatabase,
  { courses, users, emails }: { courses: string[]; users: string[]; emails: string[] },
) {
  await database`DELETE FROM "Course" WHERE id = ANY(${courses})`;
  await database`DELETE FROM "user" WHERE id = ANY(${users})`;
  await database`DELETE FROM "EmailCode" WHERE email = ANY(${emails})`;
}

async function findUserByEmail(email: string) {
  const [user] = await withDatabase(
    (database) => database<{ id: string; email: string }[]>`
      SELECT id, email FROM "user" WHERE email = ${email}`,
  );
  return user;
}

function makeIds(ref: RunRef) {
  const prefix = `bruno-${ref.suite}-${ref.runId.replaceAll("-", "")}`;
  const slug = (name: string) => `${prefix}-${name}`;
  return {
    admin: `${prefix}-admin`,
    learnerA: `${prefix}-learner-a`,
    learnerB: `${prefix}-learner-b`,
    publishedCourse: `${prefix}-published-course`,
    publishedSlug: slug("published-course"),
    draftCourse: `${prefix}-draft-course`,
    draftSlug: slug("draft-course"),
    archivedCourse: `${prefix}-archived-course`,
    archivedSlug: slug("archived-course"),
    activeCourse: `${prefix}-active-course`,
    activeSlug: slug("active-course"),
    activeChapter: `${prefix}-active-chapter`,
    activeLesson: `${prefix}-active-lesson`,
    pendingCourse: `${prefix}-pending-course`,
    pendingSlug: slug("pending-course"),
    pendingChapter: `${prefix}-pending-chapter`,
    pendingLesson: `${prefix}-pending-lesson`,
    unenrolledCourse: `${prefix}-unenrolled-course`,
    unenrolledSlug: slug("unenrolled-course"),
    unenrolledChapter: `${prefix}-unenrolled-chapter`,
    unenrolledLesson: `${prefix}-unenrolled-lesson`,
    chapterA: `${prefix}-chapter-a`,
    chapterB: `${prefix}-chapter-b`,
    lessonA: `${prefix}-lesson-a`,
    lessonB: `${prefix}-lesson-b`,
  };
}

function makeActor(ref: RunRef, actor: Actor, id: string, password: string): ActorFixture {
  const suffix = actor === "learnerA" ? "learner-a" : actor === "learnerB" ? "learner-b" : "admin";
  const scope = ref.runId.replaceAll("-", "");
  return { id, email: `bruno-${ref.suite}-${scope}-${suffix}@example.com`, password };
}

function makeManifest(fixtures: RunFixtures): RunManifest {
  const actors = Object.fromEntries(
    actorOrder.map((actor) => {
      const { password: _password, ...publicActor } = fixtures.actors[actor];
      return [actor, publicActor];
    }),
  ) as RunManifest["actors"];
  const userResources: OwnedResource[] = actorOrder
    .filter((actor) => fixtures.ref.suite !== "auth" || actor !== "learnerA")
    .map((actor) => ({ kind: "database", id: fixtures.actors[actor].id }));
  const courseResources: OwnedResource[] = Object.entries(fixtures.ids)
    .filter(([name]) => name.endsWith("Course"))
    .map(([, id]) => ({ kind: "database", id }));
  return {
    version: 1,
    status: "active",
    ref: fixtures.ref,
    actors,
    ids: fixtures.ids,
    resources: [...userResources, ...courseResources],
    retained: [],
    ownedStorageKeys: [],
  };
}

function hydrateFixtures(manifest: RunManifest): RunFixtures {
  const password = getBrunoPassword();
  return {
    ref: manifest.ref,
    actors: Object.fromEntries(
      actorOrder.map((actor) => [actor, { ...manifest.actors[actor], password }]),
    ) as Record<Actor, ActorFixture>,
    ids: manifest.ids,
  };
}

export async function setupRun(
  ref: RunRef,
  persistManifest = writeRunManifest,
): Promise<RunFixtures> {
  return withRunLock(ref, async () => {
    const previous = await readRunManifest(ref);
    if (previous?.status === "active") return hydrateFixtures(previous);
    if (previous?.status === "cleaning") throw new Error("cleanup must finish before setup retry");
    const password = getBrunoPassword();
    const passwordHash = await hashPassword(password);
    const ids = makeIds(ref);
    const actors = Object.fromEntries(
      actorOrder.map((actor) => [actor, makeActor(ref, actor, ids[actor], password)]),
    ) as Record<Actor, ActorFixture>;
    const fixtures: RunFixtures = { ref, actors, ids };
    const rows = buildRows({
      actors,
      ids,
      passwordHash,
      assetPrefix: `bruno-fixtures/${ref.runId}`,
      omitLearnerA: ref.suite === "auth",
      includeArchivedEnrollments: ref.suite === "learning-access",
    });
    await persistManifest(ref, { ...makeManifest(fixtures), status: "preparing" });
    await withDatabase((database) =>
      database.begin(async (transaction) => {
        await deleteOwnedRows(transaction, {
          courses: Object.entries(ids)
            .filter(([name]) => name.endsWith("Course"))
            .map(([, id]) => id),
          users: actorOrder.map((actor) => actors[actor].id),
          emails: actorOrder.map((actor) => actors[actor].email),
        });
        await insertRows(transaction, rows);
      }),
    );

    await persistManifest(ref, makeManifest(fixtures));
    return fixtures;
  });
}

export async function readRun(ref: RunRef): Promise<RunFixtures> {
  const manifest = await readRunManifest(ref);
  if (manifest?.status !== "active") throw new Error("active run was not found");
  return hydrateFixtures(manifest);
}

export async function recordRegisteredActor(ref: RunRef, actor: Actor) {
  return withRunLock(ref, async () => {
    const manifest = await readRunManifest(ref);
    if (manifest?.status !== "active") throw new Error("active run was not found");
    if (ref.suite !== "auth" || actor !== "learnerA") {
      throw new Error("only the reserved auth learnerA account can be registered");
    }

    const reserved = manifest.actors[actor];
    const user = await findUserByEmail(reserved.email);
    if (!user) throw new Error("nobody signed up with the reserved email of this run");
    const userId = user.id;

    const next = {
      ...manifest,
      actors: { ...manifest.actors, [actor]: { ...reserved, id: userId } },
      resources: manifest.resources.some(
        (resource) => resource.kind === "database" && resource.id === userId,
      )
        ? manifest.resources
        : [...manifest.resources, { kind: "database" as const, id: userId }],
    };
    await writeRunManifest(ref, next);
    return { id: user.id, email: user.email };
  });
}

export async function recordResource(ref: RunRef, resource: OwnedResource) {
  await updateRunManifest(ref, (manifest) => {
    if (resource.kind === "database") {
      const ownedIds = new Set(Object.values(manifest.ids));
      for (const actor of Object.values(manifest.actors)) ownedIds.add(actor.id);
      if (!ownedIds.has(resource.id)) throw new Error("database resource is not owned by this run");
    }
    if (resource.kind === "storage") assertOwnedStorageKey(ref, resource.key);
    const resources = manifest.resources.filter(
      (entry) => JSON.stringify(entry) !== JSON.stringify(resource),
    );
    return { ...manifest, resources: [...resources, resource] };
  });
}

export async function cleanupRun(
  ref: RunRef,
  removeStorageObject: typeof deleteOwnedObject = deleteOwnedObject,
  removePaymentResource: (
    ref: RunRef,
    resource: Extract<OwnedResource, { kind: "stripe-customer" | "stripe-session" }>,
  ) => Promise<"deleted" | "retained"> = async (paymentRef, resource) => {
    const runtime = await import("../brunoPaymentRuntime.js");
    return runtime.cleanupRunPaymentResource(paymentRef, resource);
  },
  discoverPaymentResources: (
    ref: RunRef,
    manifest: RunManifest,
  ) => Promise<OwnedResource[]> = async (paymentRef, manifest) => {
    const runtime = await import("../brunoPaymentRuntime.js");
    return runtime.discoverRunPaymentResources(paymentRef, manifest);
  },
): Promise<{ remaining: string[]; retained: string[] }> {
  return withRunLock(ref, async () => {
    let manifest = await readRunManifest(ref);
    if (!manifest) throw new Error("run manifest was not found");
    if (manifest.status === "cleaned" && !["auth", "payment", "storage"].includes(ref.suite)) {
      return {
        remaining: [],
        retained: (manifest.retained ?? []).map((resource) =>
          resource.kind === "storage" ? resource.key : resource.id,
        ),
      };
    }

    if (ref.suite === "auth") {
      const expected = makeActor(ref, "learnerA", makeIds(ref).learnerA, "");
      if (manifest.actors.learnerA.email !== expected.email)
        throw new Error("reserved auth email is not run-owned");
      const user = await findUserByEmail(expected.email);
      if (user)
        manifest = {
          ...manifest,
          actors: { ...manifest.actors, learnerA: { id: user.id, email: user.email } },
        };
    }
    if (ref.suite === "payment") {
      const discovered = await discoverPaymentResources(ref, manifest);
      const resources = [...manifest.resources];
      for (const resource of discovered) {
        if (
          !resources.some((entry) => JSON.stringify(entry) === JSON.stringify(resource)) &&
          !(manifest.retained ?? []).some(
            (entry) => JSON.stringify(entry) === JSON.stringify(resource),
          )
        )
          resources.push(resource);
      }
      manifest = { ...manifest, resources };
    }
    if (ref.suite === "storage") {
      const ownedStorageKeys = [
        ...new Set([
          ...(manifest.ownedStorageKeys ?? []),
          ...manifest.resources
            .filter((resource) => resource.kind === "storage")
            .map((resource) => resource.key),
        ]),
      ];
      const resources = [...manifest.resources];
      for (const key of ownedStorageKeys) {
        assertOwnedStorageKey(ref, key);
        if (!resources.some((entry) => entry.kind === "storage" && entry.key === key))
          resources.push({ kind: "storage", key });
      }
      manifest = { ...manifest, resources, ownedStorageKeys };
    }
    // Persist discoveries before deleting the only database linkage to created resources.
    manifest = { ...manifest, status: "cleaning" };
    await writeRunManifest(ref, manifest);
    const actorIds = Object.values(manifest.actors).map((actor) => actor.id);
    const courseIds = manifest.resources
      .filter(
        (resource): resource is Extract<OwnedResource, { kind: "database" }> =>
          resource.kind === "database" && Object.values(manifest.ids).includes(resource.id),
      )
      .map((resource) => resource.id);
    const providerResources = manifest.resources.filter((resource) => resource.kind !== "database");

    const emails = Object.values(manifest.actors).map((actor) => actor.email);
    await withDatabase((database) =>
      database.begin((transaction) =>
        deleteOwnedRows(transaction, { courses: courseIds, users: actorIds, emails }),
      ),
    );

    const cleanupOrder = [...providerResources].sort((left, right) => {
      const rank = (resource: OwnedResource) =>
        resource.kind === "stripe-session"
          ? 0
          : resource.kind === "storage"
            ? 1
            : resource.kind === "stripe-customer"
              ? 2
              : 3;
      return rank(left) - rank(right);
    });
    const remainingResources = [] as typeof providerResources;
    const retainedResources = [...(manifest.retained ?? [])];
    for (const resource of cleanupOrder) {
      try {
        if (resource.kind === "storage") {
          await removeStorageObject(ref, resource.key);
        } else if (resource.kind === "stripe-customer" || resource.kind === "stripe-session") {
          const outcome = await removePaymentResource(ref, resource);
          if (outcome === "retained") retainedResources.push(resource);
        }
      } catch {
        remainingResources.push(resource);
      }
    }
    const remaining = remainingResources.map((resource) =>
      resource.kind === "storage" ? resource.key : resource.id,
    );
    await writeRunManifest(ref, {
      ...manifest,
      status: remaining.length ? "cleaning" : "cleaned",
      resources: remainingResources,
      retained: retainedResources,
    });
    return {
      remaining,
      retained: retainedResources.map((resource) =>
        resource.kind === "storage" ? resource.key : resource.id,
      ),
    };
  });
}
