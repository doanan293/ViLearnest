import { randomInt, randomUUID } from "node:crypto";
import { type BrowserContext, test as base, expect, type Page } from "@playwright/test";
import {
  type Actor,
  type CodePurpose,
  cleanupProductFixtures,
  openTestDatabase,
  type ProductFixtures,
  readEmailedCode,
  setupProductFixtures,
} from "@vilearnest/test-support";

const LAST_BYTE = 255;

type Fixtures = {
  lms: ProductFixtures;
  /** Reads the code that the API emailed to an address. */
  readCode: (email: string, purpose: CodePurpose) => Promise<string>;
};

export const test = base.extend<Fixtures>({
  // Each test is a visitor with an address of its own, because the API limits requests by address.
  // Playwright needs a destructured first argument, even without dependencies.
  extraHTTPHeaders: async ({ browserName: _browserName }, use) => {
    await use({ "x-forwarded-for": `198.51.100.${randomInt(1, LAST_BYTE)}` });
  },
  // Pictures come from other hosts. Tests do not need them, and must not wait for them.
  context: async ({ context }, use) => {
    await context.route(
      (url) => url.hostname !== "localhost",
      (route) => route.abort(),
    );
    await use(context);
  },
  lms: async ({ browserName: _browserName }, use) => {
    const scope = randomUUID();
    try {
      await use(await setupProductFixtures(scope));
    } finally {
      await cleanupProductFixtures(scope);
    }
  },
  readCode: async ({ browserName: _browserName }, use) => {
    const database = openTestDatabase();
    try {
      await use((email, purpose) => readEmailedCode(database, email, purpose));
    } finally {
      await database.end();
    }
  },
});

export { expect };

/** Calls the API as the visitor of an open page, from the browser like the web app does. */
export function callApi(page: Page, path: string, post?: object) {
  return page.evaluate(
    async ([url, body]) => {
      const response = await fetch(url, {
        method: body ? "POST" : "GET",
        headers: { "content-type": "application/json" },
        ...(body ? { body: JSON.stringify(body) } : {}),
      });
      const text = await response.text();
      return { status: response.status, body: text ? JSON.parse(text) : null };
    },
    [path, post] as const,
  );
}

export async function signIn(context: BrowserContext, { email, password }: Actor) {
  const page = await context.newPage();
  await page.goto("/vi/login");
  const { status } = await callApi(page, "/api/v1/auth/sign-in/password", { email, password });
  expect(status).toBe(204);
  await page.close();
}
