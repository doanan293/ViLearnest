import { env } from "@/lib/env";

/** The address of a stored file. A key that is already an address stays as it is. */
export function storageUrl(key: string) {
  return /^https?:\/\//i.test(key) ? key : `${env.NEXT_PUBLIC_STORAGE_URL}/${key}`;
}

/** Whether `address` is a file in our own storage. */
export function isStorageUrl(address: URL) {
  return address.href.startsWith(`${env.NEXT_PUBLIC_STORAGE_URL}/`);
}
