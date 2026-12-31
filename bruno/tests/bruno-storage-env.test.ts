import { describe, expect, it } from "@jest/globals";
import { getMissingBrunoStorageEnv } from "../tooling/bruno-storage-env.js";

describe("bruno storage env", () => {
  it("returns no missing names when all storage variables are present", () => {
    expect(
      getMissingBrunoStorageEnv({
        STORAGE_ACCESS_KEY_ID: "key",
        STORAGE_SECRET_ACCESS_KEY: "secret",
        STORAGE_ENDPOINT: "http://localhost:9000",
        STORAGE_REGION: "us-east-1",
        STORAGE_BUCKET: "andv-lms-test",
      }),
    ).toEqual([]);
  });

  it("names every variable that is missing", () => {
    expect(getMissingBrunoStorageEnv({})).toEqual([
      "STORAGE_ACCESS_KEY_ID",
      "STORAGE_SECRET_ACCESS_KEY",
      "STORAGE_ENDPOINT",
      "STORAGE_REGION",
      "STORAGE_BUCKET",
    ]);
  });
});
