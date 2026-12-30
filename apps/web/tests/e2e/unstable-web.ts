import { spawn } from "node:child_process";
import { once } from "node:events";
import { createServer, request } from "node:http";

const API_PORT = 5002;
const UNSTABLE_API_PORT = 5003;
const WEB_PORT = 3003;

export const UNSTABLE_WEB_URL = `http://localhost:${WEB_PORT}`;

/** Passes requests on to the API, or drops them like an API that is down. */
function createUnstableApi() {
  const state = { isDown: false };
  const server = createServer((incoming, outgoing) => {
    if (state.isDown) {
      incoming.socket.destroy();
      return;
    }
    const { headers, method, url } = incoming;
    const passed = request(
      { host: "localhost", port: API_PORT, path: url, method, headers },
      (answer) => {
        outgoing.writeHead(answer.statusCode ?? 0, answer.headers);
        answer.pipe(outgoing);
      },
    );
    incoming.pipe(passed);
  });
  return { server, state };
}

/** A second web server from the same build, whose API can be switched off. */
export async function startUnstableWeb() {
  const { server, state } = createUnstableApi();
  server.listen(UNSTABLE_API_PORT);
  await once(server, "listening");
  const web = spawn(
    process.execPath,
    [require.resolve("next/dist/bin/next"), "start", "-p", String(WEB_PORT), "-H", "localhost"],
    {
      env: {
        ...process.env,
        NODE_ENV: "production",
        INTERNAL_API_URL: `http://localhost:${UNSTABLE_API_PORT}`,
        PROXY_SHARED_SECRET: "e2e-only-secret-of-32-or-more-characters",
      },
      stdio: ["ignore", "pipe", "inherit"],
    },
  );
  for await (const line of web.stdout) if (String(line).includes("Ready")) break;

  return {
    setApiDown: (isDown: boolean) => {
      state.isDown = isDown;
    },
    stop: async () => {
      const stopped = once(web, "exit");
      web.kill("SIGTERM");
      await stopped;
      server.closeAllConnections();
      server.close();
    },
  };
}
