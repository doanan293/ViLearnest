import { expect, it } from "@jest/globals";

import { hashPassword, requireTestDatabaseUrl } from "../src/index.ts";

it.each([
  undefined,
  "",
  "nonsense",
  "postgres://u:hunter2@h/app",
  "postgres://u:hunter2@h/contest",
])("refuses the database %s", (url) => {
  const read = () => requireTestDatabaseUrl({ TEST_DATABASE_URL: url });
  expect(read).toThrow("TEST_DATABASE_URL");
  expect(read).not.toThrow("hunter2");
});

it("accepts a database for tests", () => {
  const url = "postgres://u:p@h/vilearnest_test_e2e";
  expect(requireTestDatabaseUrl({ TEST_DATABASE_URL: ` ${url} ` })).toBe(url);
});

it("hashes passwords as Better Auth did", async () => {
  // The same pair is in scrypt_hasher.rs.
  const stored =
    "da3dde717e78084a5ba2c124f34e8977:8e77d31bb92286642aefc0f1ee9a9e210b34141d54a323a162e4338c3326286c7ac8ff61d02d55bd1f3b52d9e90803c0fb5386d99459e9348455f713333b36c4";
  expect(await hashPassword("Compat-Pass-123!", stored.split(":")[0])).toBe(stored);
  expect(await hashPassword("a")).not.toBe(await hashPassword("a"));
});
