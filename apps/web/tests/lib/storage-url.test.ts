import { isStorageUrl, storageUrl } from "@/lib/storage-url";

// `NEXT_PUBLIC_STORAGE_URL` comes from `jest.config.mjs`.
describe("storageUrl", () => {
  it("puts a key behind the address of the storage", () => {
    expect(storageUrl("courses/cover.png")).toBe("https://files.test/bucket/courses/cover.png");
  });

  it("keeps an address", () => {
    expect(storageUrl("https://example.com/a.png")).toBe("https://example.com/a.png");
  });
});

describe("isStorageUrl", () => {
  it.each([
    ["https://files.test/bucket/avatars/me.png", true],
    ["http://files.test/bucket/avatars/me.png", false],
    ["https://files.test:8443/bucket/me.png", false],
    ["https://files.test/other/me.png", false],
    ["https://files.test/bucket-of-others/me.png", false],
    ["https://files.test/bucket/../other/me.png", false],
    ["https://files.test/bucket/%2e%2e/other/me.png", false],
    ["https://files.test.evil.example/bucket/me.png", false],
    ["https://user@files.test/bucket/me.png", false],
    ["http://169.254.169.254/latest", false],
  ])("%s: %s", (address, expected) => {
    expect(isStorageUrl(new URL(address))).toBe(expected);
  });
});
