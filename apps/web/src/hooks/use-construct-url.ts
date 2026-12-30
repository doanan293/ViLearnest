import { env } from "@/lib/env";

/** The address of a stored picture. A key that is already an address stays as it is. */
export function useConstructUrl(key: string) {
  if (/^https?:\/\//i.test(key)) {
    return key;
  }

  return `https://${env.NEXT_PUBLIC_S3_BUCKET_NAME_IMAGES}.t3.storage.dev/${key}`;
}
