// Rules on Cargo.toml and package.json files.

const PURE = ["async-trait", "chrono", "secrecy", "serde_json", "thiserror", "url", "uuid"];
const EXACT_VERSION = /^\d+\.\d+\.\d+(?:-[\w.]+)?$/;

/** What each layer may use. A layer that is not listed here does not exist. */
const LAYERS = {
  domain: (name) => PURE.includes(name),
  application: (name, service) => PURE.includes(name) || name === `${service}-domain`,
  infra: (name, service) =>
    ownCrates(name, service, ["domain"]) && !["axum", "tower-http", "utoipa"].includes(name),
  http: (name, service) =>
    ownCrates(name, service, ["domain", "application", "infra"]) &&
    !/^(?:sqlx|reqwest|lettre|oauth2|scrypt|aws-.*)$/.test(name),
};

function ownCrates(name, service, allowed) {
  const isOurs = name !== "tower-http" && /^[a-z]+-(?:domain|application|infra|http)$/.test(name);
  return !isOurs || allowed.some((layer) => name === `${service}-${layer}`);
}

/**
 * @param {{ name: string, layer: string, service: string, dependencies: string[], inheritsLints: boolean }[]} crates
 * @returns {string[]}
 */
export function checkCrates(crates) {
  return crates.flatMap((crate) => {
    const allows = LAYERS[crate.layer];
    if (!allows)
      return [`${crate.name}: "${crate.layer}" is not a layer (${Object.keys(LAYERS).join(", ")})`];
    const wrong = crate.dependencies
      .filter((name) => !allows(name, crate.service))
      .map((name) => `${crate.name}: the ${crate.layer} layer must not depend on ${name}`);
    if (!crate.inheritsLints) wrong.push(`${crate.name}: add "[lints] workspace = true"`);
    return wrong;
  });
}

/**
 * @param {{ path: string, dependencies?: Record<string, string>, devDependencies?: Record<string, string> }[]} manifests
 * @returns {string[]}
 */
export function checkVersions(manifests) {
  const wanted = manifests.flatMap(({ path, dependencies, devDependencies }) =>
    Object.entries({ ...dependencies, ...devDependencies }).map(([name, version]) => ({
      path,
      name,
      version,
    })),
  );
  const first = new Map();
  for (const item of wanted) if (!first.has(item.name)) first.set(item.name, item);
  return wanted.flatMap(({ path, name, version }) => {
    if (!EXACT_VERSION.test(version))
      return [`${path}: ${name} needs an exact version, not "${version}"`];
    const other = first.get(name);
    return other.version === version
      ? []
      : [`${path}: ${name} ${version} differs from ${other.version} in ${other.path}`];
  });
}
