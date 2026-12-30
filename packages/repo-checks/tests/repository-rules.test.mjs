import { describe, expect, it } from "@jest/globals";
import { checkEnvExample, checkFileSizes } from "../src/repository-rules.mjs";

describe("environment examples", () => {
  const example = "# Port\nPORT=\nAPI_URL=http://localhost\n";
  const check = (path, text) =>
    checkEnvExample({ examplePath: ".env.example", example, sources: [{ path, text }] });

  it("needs a line for every variable the web reads", () => {
    expect(check("src/a.ts", "process.env.API_URL; process.env.NODE_ENV; process.env.CI")).toEqual(
      [],
    );
    expect(check("src/a.ts", "process.env.SECRET")).toEqual([
      ".env.example: add SECRET, read by src/a.ts",
    ]);
    expect(check("src/lib/env.ts", "  server: {\n    EXAMPLE_KEY: z.string(),\n")).toEqual([
      ".env.example: add EXAMPLE_KEY, read by src/lib/env.ts",
    ]);
  });

  it("needs a line for every field of the API settings", () => {
    const settings =
      "pub struct Settings {\n    pub port: u16,\n    pub stripe_key: SecretString,\n}";
    expect(check("http/src/settings.rs", settings)).toEqual([
      ".env.example: add STRIPE_KEY, read by http/src/settings.rs",
    ]);
  });
});

describe("file sizes", () => {
  it("rejects files over 2 MB", () => {
    const files = [
      { path: "a.png", bytes: 2_000_000 },
      { path: "b.mp4", bytes: 2_000_001 },
    ];
    expect(checkFileSizes(files)).toEqual([
      "b.mp4: larger than 2 MB, keep it outside the repository",
    ]);
  });
});
