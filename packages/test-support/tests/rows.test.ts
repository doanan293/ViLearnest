import { expect, it } from "@jest/globals";

import { buildRows, describeProductFixtures } from "../src/index.ts";

const A = "123e4567-e89b-42d3-a456-426614174000";
const B = "223e4567-e89b-42d3-a456-426614174000";

function rows(scope: string, omitLearnerA = false) {
  const fixtures = describeProductFixtures(scope);
  return buildRows({ ...fixtures, passwordHash: "hash", assetPrefix: "x", omitLearnerA });
}

it("keeps scopes apart", () => {
  const ids = (scope: string) => Object.values(rows(scope)).flatMap((all) => all.map((r) => r.id));
  const other = new Set(ids(B));
  expect(ids(A).filter((id) => id && other.has(id))).toEqual([]);
  expect(() => describeProductFixtures("not-a-uuid")).toThrow("UUID");
});

it("has a course in every state", () => {
  const { Course, Enrollment } = rows(A);
  expect(Course.map((course) => course.status)).toEqual([
    "Published",
    "Draft",
    "Archived",
    "Published",
    "Published",
    "Published",
  ]);
  expect(Enrollment.find((row) => row.status === "Pending")).toMatchObject({
    userId: `test-${A}-learnerA`,
    amount: 49,
    amountMinor: 4900,
  });
});

it("leaves out learner A and all that depends on them", () => {
  const all = Object.values(rows(A, true)).flat();
  expect(all.filter((row) => Object.values(row).includes(`test-${A}-learnerA`))).toEqual([]);
});
