import {
  cleanupRunPaymentResource,
  discoverRunPaymentResources,
} from "../bruno-payment-runtime.js";
import { deleteOwnedRows, findUserByEmail, withDatabase } from "./database.js";
import { addMissing, resourceName } from "./resources.js";
import { makeEmail } from "./run-identity.js";
import { readRunManifest, withRunLock, writeRunManifest } from "./run-store.js";
import { assertOwnedStorageKey, deleteOwnedObject } from "./storage-probe.js";
import type { OwnedResource, RunManifest, RunRef } from "./types.js";

type ProviderResource = Exclude<OwnedResource, { kind: "database" }>;
type Outcome = "deleted" | "retained" | "remaining";

/** Provider resources go in this order: a session before the customer that it belongs to. */
const DELETION_ORDER = ["stripe-session", "storage", "stripe-customer"];

/** Suites that can leave something behind after their rows are gone. */
const RECHECKED_SUITES = ["auth", "payment", "storage"];

async function findRegisteredActor(ref: RunRef, manifest: RunManifest): Promise<RunManifest> {
  const email = makeEmail(ref, "learnerA");
  if (manifest.actors.learnerA.email !== email)
    throw new Error("reserved auth email is not run-owned");
  const user = await findUserByEmail(email);
  return user ? { ...manifest, actors: { ...manifest.actors, learnerA: user } } : manifest;
}

function findStoredFiles(ref: RunRef, manifest: RunManifest): RunManifest {
  const recorded = manifest.resources.flatMap((entry) =>
    entry.kind === "storage" ? [entry.key] : [],
  );
  const ownedStorageKeys = [...new Set([...(manifest.ownedStorageKeys ?? []), ...recorded])];
  for (const key of ownedStorageKeys) assertOwnedStorageKey(ref, key);
  const files = ownedStorageKeys.map((key) => ({ kind: "storage" as const, key }));
  return { ...manifest, resources: addMissing(manifest.resources, files), ownedStorageKeys };
}

async function deleteRows(manifest: RunManifest) {
  const actors = Object.values(manifest.actors);
  const ids = Object.values(manifest.ids);
  const courses = manifest.resources.flatMap((resource) =>
    resource.kind === "database" && ids.includes(resource.id) ? [resource.id] : [],
  );
  const users = actors.map((actor) => actor.id);
  const emails = actors.map((actor) => actor.email);
  await withDatabase((database) =>
    database.begin((transaction) => deleteOwnedRows(transaction, { courses, users, emails })),
  );
}

/** What reaches the providers. Tests pass their own. */
interface Providers {
  removeFile: typeof deleteOwnedObject;
  removePayment: typeof cleanupRunPaymentResource;
  findPayments: (ref: RunRef, manifest: RunManifest) => Promise<OwnedResource[]>;
}

async function discover(ref: RunRef, manifest: RunManifest, { findPayments }: Providers) {
  if (ref.suite === "auth") return findRegisteredActor(ref, manifest);
  if (ref.suite === "storage") return findStoredFiles(ref, manifest);
  if (ref.suite !== "payment") return manifest;
  const found = await findPayments(ref, manifest);
  return { ...manifest, resources: addMissing(manifest.resources, found, manifest.retained) };
}

async function remove(
  ref: RunRef,
  resource: ProviderResource,
  { removeFile, removePayment }: Providers,
): Promise<Outcome> {
  try {
    if (resource.kind !== "storage") return await removePayment(ref, resource);
    await removeFile(ref, resource.key);
    return "deleted";
  } catch {
    return "remaining";
  }
}

async function removeAll(ref: RunRef, manifest: RunManifest, providers: Providers) {
  const pending = manifest.resources
    .filter((resource) => resource.kind !== "database")
    .sort((a, b) => DELETION_ORDER.indexOf(a.kind) - DELETION_ORDER.indexOf(b.kind));
  const remaining: OwnedResource[] = [];
  const retained = [...manifest.retained];
  for (const resource of pending) {
    const outcome = await remove(ref, resource, providers);
    if (outcome === "remaining") remaining.push(resource);
    if (outcome === "retained") retained.push(resource);
  }
  return { remaining, retained };
}

/**
 * Removes everything that one run created. What cannot be removed now stays in the manifest, so
 * that a second call tries again.
 */
export async function cleanupRun(
  ref: RunRef,
  removeFile = deleteOwnedObject,
  removePayment = cleanupRunPaymentResource,
  findPayments: Providers["findPayments"] = discoverRunPaymentResources,
): Promise<{ remaining: string[]; retained: string[] }> {
  const providers = { removeFile, removePayment, findPayments };
  return withRunLock(ref, async () => {
    const stored = await readRunManifest(ref);
    if (!stored) throw new Error("run manifest was not found");
    const known = { ...stored, retained: stored.retained ?? [] };
    if (known.status === "cleaned" && !RECHECKED_SUITES.includes(ref.suite))
      return { remaining: [], retained: known.retained.map(resourceName) };

    // Persist discoveries before deleting the only database linkage to created resources.
    const found = await discover(ref, known, providers);
    const manifest: RunManifest = { ...found, status: "cleaning" };
    await writeRunManifest(ref, manifest);
    await deleteRows(manifest);

    const { remaining, retained } = await removeAll(ref, manifest, providers);
    const status = remaining.length ? "cleaning" : "cleaned";
    await writeRunManifest(ref, { ...manifest, status, resources: remaining, retained });
    return { remaining: remaining.map(resourceName), retained: retained.map(resourceName) };
  });
}
