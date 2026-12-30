import { globSync, readFileSync } from "node:fs";

const read = (path: string) => readFileSync(path, "utf8");

describe("where the browser calls the API", () => {
  it("is in hooks, never in a component", () => {
    const components = globSync("src/**/*.tsx").filter(
      (path) => path !== "src/lib/query-hydration.tsx",
    );

    expect(components.length).toBeGreaterThan(50);
    expect(components.filter((path) => read(path).includes("lib/api/browser"))).toEqual([]);
  });
});
