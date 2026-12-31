import type { Area } from "react-easy-crop";

const AVATAR_SIZE = 320;
const JPEG_QUALITY = 0.82;

/** Cuts a square out of a picture. The area is in pixels of the picture itself. */
export async function cropAvatarImage(image: HTMLImageElement, area: Area, sourceName: string) {
  const canvas = document.createElement("canvas");
  canvas.width = AVATAR_SIZE;
  canvas.height = AVATAR_SIZE;

  const context = canvas.getContext("2d");
  if (!context) throw new Error("Could not edit avatar");
  // A JPEG has no transparency: without this, see-through parts turn black.
  context.fillStyle = "white";
  context.fillRect(0, 0, AVATAR_SIZE, AVATAR_SIZE);
  context.drawImage(image, area.x, area.y, area.width, area.height, 0, 0, AVATAR_SIZE, AVATAR_SIZE);

  const blob = await new Promise<Blob | null>((resolve) =>
    canvas.toBlob(resolve, "image/jpeg", JPEG_QUALITY),
  );
  if (!blob) throw new Error("Could not edit avatar");
  return new File([blob], `${sourceName.replace(/\.[^.]+$/, "")}-cropped.jpg`, {
    type: "image/jpeg",
  });
}
