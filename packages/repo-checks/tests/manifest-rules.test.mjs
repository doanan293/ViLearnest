import { describe, expect, it } from "@jest/globals";
import { checkCrates, checkVersions } from "../src/manifest-rules.mjs";

function crate(layer, dependencies, lints = true) {
  return { name: `api-${layer}`, layer, service: "api", dependencies, inheritsLints: lints };
}

describe("checkCrates", () => {
  it.each([
    ["domain", "sqlx"],
    ["domain", "tokio"],
    ["domain", "api-infra"],
    ["application", "axum"],
    ["application", "sqlx"],
    ["application", "api-infra"],
    ["infra", "axum"],
    ["infra", "api-application"],
    ["http", "sqlx"],
    ["http", "reqwest"],
  ])("rejects %s depending on %s", (layer, dependency) => {
    expect(checkCrates([crate(layer, [dependency])])).toHaveLength(1);
  });

  it("allows the layers to point inward", () => {
    const crates = [
      crate("domain", ["thiserror"]),
      crate("application", ["api-domain"]),
      crate("infra", ["api-domain", "sqlx"]),
      crate("http", ["api-domain", "api-application", "api-infra", "axum", "tower-http"]),
    ];
    expect(checkCrates(crates)).toEqual([]);
  });

  it("rejects an unknown layer, another service and a crate without the shared lints", () => {
    expect(checkCrates([crate("helpers", [])])).toHaveLength(1);
    expect(checkCrates([crate("infra", ["billing-domain"])])).toHaveLength(1);
    expect(checkCrates([crate("domain", [], false)])).toHaveLength(1);
  });
});

describe("checkVersions", () => {
  it("rejects two versions of one package and a version range", () => {
    const manifests = [
      { path: "a/package.json", dependencies: { zod: "4.1.0" } },
      { path: "b/package.json", devDependencies: { zod: "4.2.0", jest: "^30.0.0" } },
    ];
    expect(checkVersions(manifests)).toHaveLength(2);
  });

  it("accepts one exact version everywhere", () => {
    const manifests = [
      { path: "a/package.json", dependencies: { zod: "4.1.0" } },
      { path: "b/package.json", dependencies: { zod: "4.1.0" } },
    ];
    expect(checkVersions(manifests)).toEqual([]);
  });
});
