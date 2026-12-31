import { cropAvatarImage } from "@/features/users/lib/avatar-crop";

describe("cropAvatarImage", () => {
  const originalCreateElement = document.createElement.bind(document);

  afterEach(() => {
    jest.restoreAllMocks();
    document.createElement = originalCreateElement;
  });

  it("exports a square jpeg file from the selected crop", async () => {
    const drawn: string[] = [];
    const drawImage = jest.fn(() => drawn.push("picture"));
    const fillRect = jest.fn(() => drawn.push("background"));
    const toBlob = jest.fn((callback: BlobCallback) => {
      callback(new Blob(["cropped"], { type: "image/jpeg" }));
    });

    document.createElement = ((tagName: string) => {
      if (tagName === "canvas") {
        return {
          width: 0,
          height: 0,
          getContext: () => ({ drawImage, fillRect }),
          toBlob,
        } as unknown as HTMLCanvasElement;
      }
      return originalCreateElement(tagName);
    }) as typeof document.createElement;

    const image = document.createElement("img");
    const area = { x: 975, y: 862, width: 1600, height: 1600 };
    const file = await cropAvatarImage(image, area, "avatar.png");

    expect(file).toBeInstanceOf(File);
    expect(file.name).toBe("avatar-cropped.jpg");
    expect(file.type).toBe("image/jpeg");
    expect(drawImage).toHaveBeenCalledWith(image, 975, 862, 1600, 1600, 0, 0, 320, 320);
    // A JPEG has no transparency: what is see-through would turn black.
    expect(drawn).toEqual(["background", "picture"]);
    expect(fillRect).toHaveBeenCalledWith(0, 0, 320, 320);
    expect(toBlob).toHaveBeenCalledWith(expect.any(Function), "image/jpeg", 0.82);
  });

  it("rejects when the canvas cannot export an image", async () => {
    document.createElement = ((tagName: string) => {
      if (tagName === "canvas") {
        return {
          width: 0,
          height: 0,
          getContext: () => ({ drawImage: jest.fn(), fillRect: jest.fn() }),
          toBlob: (callback: BlobCallback) => callback(null),
        } as unknown as HTMLCanvasElement;
      }
      return originalCreateElement(tagName);
    }) as typeof document.createElement;

    const area = { x: 0, y: 0, width: 100, height: 100 };
    await expect(
      cropAvatarImage(document.createElement("img"), area, "avatar.png"),
    ).rejects.toThrow("Could not edit avatar");
  });
});
