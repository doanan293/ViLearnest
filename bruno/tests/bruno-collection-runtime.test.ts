import { spawn } from "node:child_process";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { createServer, type IncomingMessage, type ServerResponse } from "node:http";
import type { AddressInfo } from "node:net";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it, jest } from "@jest/globals";

// Starting the Bruno CLI takes many seconds while other checks use the processor.
const CLI_TIMEOUT_MS = 40_000;
const TEST_TIMEOUT_MS = 3 * CLI_TIMEOUT_MS;

let tempCollection: string | undefined;

function sendJson(
  reply: ServerResponse,
  statusCode: number,
  body: unknown,
  headers: Record<string, string> = {},
) {
  reply.writeHead(statusCode, { "content-type": "application/json", ...headers });
  reply.end(JSON.stringify(body));
}

async function runBruno(
  workingDir: string,
  request?: string,
): Promise<{ status: number | null; stdout: string; stderr: string }> {
  const executable = join(process.cwd(), "node_modules", ".bin", "bru");
  const args = ["run", ...(request ? [request] : ["runtime-tests"]), "--env", "local", "--bail"];
  return new Promise((resolve, reject) => {
    const child = spawn(executable, args, { cwd: workingDir });
    let stdout = "";
    let stderr = "";
    const timer = setTimeout(() => child.kill("SIGKILL"), CLI_TIMEOUT_MS);
    child.stdout.setEncoding("utf8").on("data", (chunk: string) => {
      stdout += chunk;
    });
    child.stderr.setEncoding("utf8").on("data", (chunk: string) => {
      stderr += chunk;
    });
    child.on("error", reject);
    child.on("close", (status) => {
      clearTimeout(timer);
      resolve({ status, stdout, stderr });
    });
  });
}

function requestFile(name: string, actor: string, path: string, postResponse = "") {
  return `meta {
  name: ${name}
  type: http
}

get {
  url: {{baseUrl}}${path}
}

vars:pre-request {
  actor: ${actor}
}
${postResponse}
tests {
  test("returns the expected runtime probe status", function() {
    expect(res.status).to.equal(200);
  });
}
`;
}

const LEARNER_COOKIE = "better-auth.session_token=learner-a-session";

/** A server that remembers which credentials each request carried. */
function createProbeServer() {
  const seen = {
    anonymousHadCredentials: false,
    learnerHadOwnCookie: false,
    externalHadCredentials: false,
  };
  const answer = (response: ServerResponse, ok: boolean) =>
    sendJson(response, ok ? 200 : 401, { ok });
  const routes: Record<string, (request: IncomingMessage, response: ServerResponse) => void> = {
    "/login": (_request, response) =>
      sendJson(
        response,
        200,
        { ok: true },
        { "set-cookie": `${LEARNER_COOKIE}; Path=/; HttpOnly; SameSite=Lax` },
      ),
    "/anonymous": (request, response) => {
      seen.anonymousHadCredentials = hasSession(request);
      answer(response, !seen.anonymousHadCredentials);
    },
    "/learner": ({ headers }, response) => {
      seen.learnerHadOwnCookie = Boolean(headers.cookie?.includes(LEARNER_COOKIE));
      answer(response, seen.learnerHadOwnCookie && !headers.authorization);
    },
    "/external": (request, response) => {
      seen.externalHadCredentials =
        hasSession(request) || Boolean(request.headers["x-bruno-helper-token"]);
      answer(response, !seen.externalHadCredentials);
    },
  };
  const server = createServer((request, response) => {
    const route = routes[request.url ?? ""];
    if (route) route(request, response);
    else sendJson(response, 404, { ok: false });
  });
  return { server, seen };
}

function hasSession({ headers }: IncomingMessage) {
  return Boolean(headers.authorization || headers.cookie?.includes("better-auth.session_token="));
}

jest.setTimeout(TEST_TIMEOUT_MS);

describe("Bruno collection actor isolation", () => {
  afterEach(async () => {
    if (tempCollection) await rm(tempCollection, { recursive: true, force: true });
  });

  it("clears stale cookies and attaches only the explicitly selected actor session", async () => {
    const { server, seen } = createProbeServer();
    await new Promise<void>((resolve) => server.listen(0, "127.0.0.1", resolve));
    const { port } = server.address() as AddressInfo;

    try {
      tempCollection = await mkdtemp(join(tmpdir(), "bruno-actor-isolation-"));
      const folder = join(tempCollection, "runtime-tests");
      const sharedCollection = await readFile(
        join(process.cwd(), "bruno", "collection.bru"),
        "utf8",
      );
      await mkdir(folder, { recursive: true });
      await writeFile(
        join(tempCollection, "bruno.json"),
        JSON.stringify({ version: "1", name: "Runtime Probe", type: "collection" }),
      );
      await writeFile(join(tempCollection, "collection.bru"), sharedCollection);
      await mkdir(join(tempCollection, "environments"), { recursive: true });
      await writeFile(
        join(tempCollection, "environments", "local.bru"),
        `vars {\n  baseUrl: http://127.0.0.1:${port}\n}\n`,
      );
      await writeFile(
        join(folder, "01-login.bru"),
        requestFile(
          "Login",
          "anonymous",
          "/login",
          `script:post-response {
  const setCookie = res.headers["set-cookie"];
  const cookie = (Array.isArray(setCookie) ? setCookie : [setCookie]).find((value) => value && value.startsWith("better-auth.session_token="));
  if (!cookie) throw new Error("session cookie is missing");
  bru.setVar("session.learnerA", cookie.split(";")[0]);
}`,
        ),
      );
      await writeFile(
        join(folder, "02-anonymous.bru"),
        requestFile("Anonymous", "anonymous", "/anonymous"),
      );
      await writeFile(
        join(folder, "03-learner.bru"),
        requestFile("Learner", "learnerA", "/learner"),
      );
      await writeFile(
        join(folder, "04-external.bru"),
        requestFile("External", "external", "/external"),
      );
      const result = await runBruno(tempCollection);

      expect(result.status).toBe(0);
      expect(seen.anonymousHadCredentials).toBe(false);
      expect(seen.learnerHadOwnCookie).toBe(true);
      expect(seen.externalHadCredentials).toBe(false);

      await writeFile(
        join(folder, "05-missing-actor.bru"),
        requestFile("Missing Actor", "learnerB", "/learner"),
      );
      const missingActor = await runBruno(tempCollection, "runtime-tests/05-missing-actor.bru");
      expect(missingActor.status).not.toBe(0);
      expect(missingActor.stdout + missingActor.stderr).toContain("session.learnerB is required");
      expect(seen.learnerHadOwnCookie).toBe(true);
    } finally {
      await new Promise<void>((resolve) => server.close(() => resolve()));
    }
  });
});
