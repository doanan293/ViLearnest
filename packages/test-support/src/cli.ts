import { parseArgs } from "node:util";

import {
  cleanupProductFixtures,
  describeProductFixtures,
  requireTestDatabaseUrl,
  setupProductFixtures,
} from "./index.ts";

/** Prints the fixtures of a scope as JSON, so that tests in other processes can use them. */
async function main() {
  const { values, positionals } = parseArgs({
    allowPositionals: true,
    options: { scope: { type: "string", default: "" } },
  });
  describeProductFixtures(values.scope);
  requireTestDatabaseUrl();
  switch (positionals[0]) {
    case "validate":
      return;
    case "setup":
      return print(await setupProductFixtures(values.scope));
    case "cleanup":
      await cleanupProductFixtures(values.scope);
      return print({ cleaned: values.scope });
    default:
      throw new Error("Usage: cli.ts setup|cleanup|validate --scope <uuid>");
  }
}

function print(result: object) {
  process.stdout.write(JSON.stringify(result));
}

main().catch((error: Error) => {
  process.stderr.write(`${error.message}\n`);
  process.exitCode = 1;
});
