import { updateRunManifest } from "./run-store.js";
import { assertOwnedStorageKey } from "./storage-probe.js";
import type { OwnedResource, RunRef } from "./types.js";

/** How a resource is called in reports. */
export function resourceName(resource: OwnedResource) {
  return resource.kind === "storage" ? resource.key : resource.id;
}

const isSame = (left: OwnedResource) => (right: OwnedResource) =>
  left.kind === right.kind && resourceName(left) === resourceName(right);

/** Adds the resources that are not in the list yet. */
export function addMissing(
  resources: OwnedResource[],
  found: OwnedResource[],
  ignored: OwnedResource[] = [],
) {
  const merged = [...resources];
  for (const resource of found)
    if (![...merged, ...ignored].some(isSame(resource))) merged.push(resource);
  return merged;
}

export async function recordResource(ref: RunRef, resource: OwnedResource) {
  await updateRunManifest(ref, (manifest) => {
    if (resource.kind === "database") {
      const ownedIds = new Set(Object.values(manifest.ids));
      for (const actor of Object.values(manifest.actors)) ownedIds.add(actor.id);
      if (!ownedIds.has(resource.id)) throw new Error("database resource is not owned by this run");
    }
    if (resource.kind === "storage") assertOwnedStorageKey(ref, resource.key);
    const resources = manifest.resources.filter((entry) => !isSame(resource)(entry));
    return { ...manifest, resources: [...resources, resource] };
  });
}
