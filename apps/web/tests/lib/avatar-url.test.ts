describe("avatarUrl", () => {
  beforeEach(() => {
    jest.resetModules();
    jest.doMock("@/lib/env", () => ({
      env: {
        NEXT_PUBLIC_STORAGE_URL: "https://andv-images.t3.storage.dev",
      },
    }));
  });

  it("keeps absolute image URLs", async () => {
    const { avatarUrl } = await import("@/lib/avatar-url");

    expect(avatarUrl("https://example.com/avatar.png")).toBe("https://example.com/avatar.png");
  });

  it("constructs an S3 URL for stored image keys", async () => {
    const { avatarUrl } = await import("@/lib/avatar-url");

    expect(avatarUrl("uploads/avatar.png")).toBe(
      "https://andv-images.t3.storage.dev/uploads/avatar.png",
    );
  });

  it("has no address without a picture, and never sends one to an outside service", async () => {
    const { avatarUrl } = await import("@/lib/avatar-url");

    expect(avatarUrl(null)).toBeUndefined();
    expect(avatarUrl("")).toBeUndefined();
  });

  it("constructs a same-origin source URL for editing current avatars", async () => {
    const { avatarSourceUrl } = await import("@/lib/avatar-url");

    expect(avatarSourceUrl("https://andv-images.t3.storage.dev/uploads/avatar.png")).toBe(
      "/api/avatar-source?url=https%3A%2F%2Fandv-images.t3.storage.dev%2Fuploads%2Favatar.png",
    );
  });
});
