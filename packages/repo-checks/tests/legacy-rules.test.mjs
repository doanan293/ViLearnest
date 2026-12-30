import { expect, it } from "@jest/globals";
import { compareWithLegacy } from "../src/legacy-rules.mjs";

it("reports a new violation and an entry that is no longer needed", () => {
  const found = ["noConsole old.ts", "noConsole new.ts"];
  const listed = ["noConsole old.ts", "noConsole fixed.ts"];
  expect(compareWithLegacy(found, listed)).toEqual([
    "new violation: noConsole new.ts",
    "fixed, remove it from the list: noConsole fixed.ts",
  ]);
});

it("accepts an exact match", () => {
  expect(compareWithLegacy(["noConsole a.ts"], ["noConsole a.ts"])).toEqual([]);
});
