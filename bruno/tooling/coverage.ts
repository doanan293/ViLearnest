import { readdir, readFile } from "node:fs/promises";
import { join, relative, sep } from "node:path";
import { parseRequest } from "@usebruno/filestore";

export type RouteEntry = { method: string; path: string };
type Scenario = { id: string; layer: "bruno" | "backend"; files: string[]; purpose: string };
export type CoverageEntry = {
  route: RouteEntry;
  access: "public" | "session" | "admin" | "signature" | "helper";
  scenarios: Scenario[];
  exclusion?: string;
};
export type ParsedBrunoRequest = RouteEntry & {
  file: string;
  url: string;
  expectedStatuses: number[];
  actor?: string | undefined;
};
export type ScenarioEvidence = Record<string, "passed" | "failed" | "not-run">;

const METHODS = ["get", "put", "post", "delete", "patch"];

/** Lists every operation in the API's document. The API checks that nothing is missing there. */
export async function collectRegisteredRoutes(document: string): Promise<RouteEntry[]> {
  const { paths } = JSON.parse(await readFile(document, "utf8")) as {
    paths: Record<string, object>;
  };
  return Object.entries(paths)
    .flatMap(([path, item]) =>
      Object.keys(item)
        .filter((method) => METHODS.includes(method))
        .map((method) => normalizeRoute({ method, path })),
    )
    .sort((left, right) => routeKey(left).localeCompare(routeKey(right)));
}

export async function parseBrunoRequests(root: string): Promise<ParsedBrunoRequest[]> {
  const files = await listFiles(root);
  const requests: ParsedBrunoRequest[] = [];
  for (const absolutePath of files.filter(
    (file) => file.endsWith(".bru") && !/(?:^|\/)(?:folder|collection)\.bru$/.test(file),
  )) {
    const content = await readFile(absolutePath, "utf8");
    let parsed: {
      type?: string;
      request?: {
        method?: string;
        url?: string;
        tests?: string;
        vars?: { req?: { name: string; value: string; enabled?: boolean }[] };
      };
    };
    try {
      parsed = parseRequest(content, { format: "bru" });
    } catch (error) {
      throw new Error(
        `Could not parse Bruno request ${relative(root, absolutePath)}: ${String(error)}`,
        { cause: error },
      );
    }
    if (parsed.type !== "http-request" || !parsed.request?.method || !parsed.request?.url) continue;
    const tests = parsed.request.tests ?? "";
    const statusMatches = [
      ...tests.matchAll(/res\.status\s*\)\s*\.to\.(?:equal|equals)\(\s*(\d{3})\s*\)/g),
    ];
    requests.push({
      file: relative(root, absolutePath).split(sep).join("/"),
      method: String(parsed.request.method).toUpperCase(),
      path: requestPath(parsed.request.url),
      url: parsed.request.url,
      expectedStatuses: statusMatches.map((match) => Number(match[1])),
      actor: parsed.request.vars?.req?.find(
        (variable) => variable.name === "actor" && variable.enabled !== false,
      )?.value,
    });
  }
  return requests.sort((left, right) => left.file.localeCompare(right.file));
}

/** Finds a file that a scenario names but that does not test the route. */
function checkFile(
  file: string,
  { scenario, route }: { scenario: Scenario; route: RouteEntry },
  requests: ParsedBrunoRequest[],
): string[] {
  const key = routeKey(route);
  const matches = requests.filter((request) => request.file === file);
  if (matches.length === 0)
    return [`inventory scenario ${scenario.id} references missing request ${file}`];
  if (matches.some((request) => requestMatchesRoute(request, route))) return [];
  const wrongMethod = matches.find((request) => requestPathMatches(request.path, route.path));
  return wrongMethod
    ? [`scenario ${scenario.id} uses ${wrongMethod.method} for ${key}`]
    : [`scenario ${scenario.id} request ${file} does not match ${key}`];
}

/** Finds the kinds of visitor that no scenario of a route covers. */
function checkAccess(entry: CoverageEntry, requests: ParsedBrunoRequest[]): string[] {
  const key = routeKey(entry.route);
  const isTested = (actors: string[], isExpected: (status: number) => boolean) =>
    requests.some(
      (request) =>
        actors.includes(request.actor ?? "") && request.expectedStatuses.some(isExpected),
    );
  const errors: string[] = [];
  const needsSession = entry.access === "session" || entry.access === "admin";
  if (needsSession && !isTested(["anonymous"], (status) => status === 401))
    errors.push(`protected route ${key} has no anonymous 401 scenario`);
  if (entry.access === "admin" && !isTested(["learnerA", "learnerB"], (status) => status === 403))
    errors.push(`admin route ${key} has no authenticated learner 403 scenario`);
  if (entry.access === "public" && !hasSuccess(entry, requests))
    errors.push(
      `public route ${key} has no successful scenario; 401-only coverage is insufficient`,
    );
  return errors;
}

function hasSuccess(entry: CoverageEntry, requests: ParsedBrunoRequest[]) {
  const isSuccess = (status: number) => status >= 200 && status < 300;
  return (
    requests.some((request) => request.expectedStatuses.some(isSuccess)) ||
    entry.scenarios.some(
      ({ layer, purpose }) =>
        layer === "backend" && !/401|unauthorized|unauthenticated/i.test(purpose),
    )
  );
}

function checkEntry(entry: CoverageEntry, requests: ParsedBrunoRequest[]): string[] {
  const route = normalizeRoute(entry.route);
  const scenarios = entry.scenarios.filter((scenario) => scenario.layer === "bruno");
  const files = scenarios.flatMap((scenario) => scenario.files);
  return [
    ...(entry.scenarios.length === 0 ? [`product route ${routeKey(route)} has no scenarios`] : []),
    ...scenarios.flatMap((scenario) =>
      scenario.files.flatMap((file) => checkFile(file, { scenario, route }, requests)),
    ),
    ...checkAccess(
      entry,
      requests.filter((request) => files.includes(request.file)),
    ),
  ];
}

export function validateCoverage(
  routes: RouteEntry[],
  requests: ParsedBrunoRequest[],
  inventory: CoverageEntry[],
): string[] {
  const listed = new Set(inventory.map((entry) => routeKey(entry.route)));
  const registered = new Set(routes.map(routeKey));
  const errors = routes
    .filter((route) => !listed.has(routeKey(route)))
    .map((route) => `registered route ${routeKey(route)} is missing from inventory`);

  for (const entry of inventory) {
    const key = routeKey(entry.route);
    if (entry.exclusion?.trim()) continue;
    if (!registered.has(key)) errors.push(`inventory route ${key} is not registered`);
    if (entry.exclusion !== undefined)
      errors.push(`excluded route ${key} needs an explicit reason`);
    errors.push(...checkEntry(entry, requests));
  }

  return [...new Set(errors)].sort();
}

export function renderCoverageReport(inventory: CoverageEntry[], evidence: ScenarioEvidence = {}) {
  const rows = inventory
    .slice()
    .sort((left, right) => routeKey(left.route).localeCompare(routeKey(right.route)))
    .map((entry) => {
      const scenarios = entry.exclusion
        ? `Excluded: ${entry.exclusion}`
        : entry.scenarios
            .map(
              (scenario) =>
                `${scenario.id} (${scenario.layer}; ${evidence[scenario.id] ?? "not-run"})`,
            )
            .join("<br>");
      return `| \`${entry.route.method.toUpperCase()} ${entry.route.path}\` | ${entry.access} | ${scenarios} |`;
    });
  return [
    "# Bruno business coverage",
    "",
    "This report separates declared scenario coverage from observed execution. A `not-run` status means no run evidence was supplied to the generator.",
    "",
    `Generated: ${new Date().toISOString().slice(0, 10)}`,
    "",
    "| Registered operation | Access | Scenarios and last supplied execution evidence |",
    "| --- | --- | --- |",
    ...rows,
    "",
  ].join("\n");
}

function routeKey(route: RouteEntry) {
  return `${route.method.toUpperCase()} ${normalizePath(route.path)}`;
}

async function listFiles(root: string, directory = root): Promise<string[]> {
  const entries = await readdir(directory, { withFileTypes: true });
  const nested = await Promise.all(
    entries
      .filter((entry) => !["environments", "node_modules", ".git", "reports"].includes(entry.name))
      .map((entry) => {
        const path = join(directory, entry.name);
        return entry.isDirectory() ? listFiles(root, path) : [path];
      }),
  );
  return nested.flat();
}

function requestPath(url: string) {
  const substituted = url
    .replace(/^\{\{[^}]+\}\}/, "http://bruno.local")
    .replace(/\{\{([^}]+)\}\}/g, ":$1");
  return new URL(substituted, "http://bruno.local").pathname;
}

function normalizeRoute(route: RouteEntry): RouteEntry {
  return { method: route.method.toUpperCase(), path: normalizePath(route.path) };
}

function normalizePath(path: string) {
  const withoutTrailingSlash = path.length > 1 ? path.replace(/\/+$/, "") : path;
  return withoutTrailingSlash.replace(/\{([^}]+)\}/g, ":$1").replace(/\{\{([^}]+)\}\}/g, ":$1");
}

function requestMatchesRoute(request: RouteEntry, route: RouteEntry) {
  return (
    request.method.toUpperCase() === route.method.toUpperCase() &&
    requestPathMatches(request.path, route.path)
  );
}

function requestPathMatches(requestPathValue: string, routePathValue: string) {
  const request = normalizePath(requestPathValue).split("/");
  const route = normalizePath(routePathValue).split("/");
  if (route.at(-1) === "*") return request.slice(0, -1).join("/") === route.slice(0, -1).join("/");
  return (
    request.length === route.length &&
    route.every((segment, index) => segment.startsWith(":") || segment === request[index])
  );
}
