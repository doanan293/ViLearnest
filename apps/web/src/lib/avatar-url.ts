import { storageUrl } from "@/lib/storage-url";

/** The address of a picture: an uploaded one, one from Google or GitHub, or a generated one. */
export function avatarUrl(image: string | null | undefined, email: string | null | undefined) {
  return image ? storageUrl(image) : `https://avatar.vercel.sh/${email ?? "user"}`;
}

/** The same picture from our own domain, so that the browser may crop it. */
export function avatarSourceUrl(imageUrl: string) {
  return `/api/avatar-source?url=${encodeURIComponent(imageUrl)}`;
}
