import { buildRows, hashPassword, insertRows } from "@vilearnest/test-support";
import { getBrunoPassword } from "./content.js";
import { deleteOwnedRows, findUserByEmail, withDatabase } from "./database.js";
import { makeEmail, makeIds } from "./run-identity.js";
import { readRunManifest, withRunLock, writeRunManifest } from "./run-store.js";
import type {
  Actor,
  ActorFixture,
  OwnedResource,
  RunFixtures,
  RunManifest,
  RunRef,
} from "./types.js";

const actorOrder: Actor[] = ["admin", "learnerA", "learnerB"];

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
      actorOrder.map((actor) => [
        actor,
        { id: ids[actor], email: makeEmail(ref, actor), password },
      ]),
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
