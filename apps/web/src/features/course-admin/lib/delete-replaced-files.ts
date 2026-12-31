import { browserApi } from "@/lib/api/browser";

type FileKey = string | null | undefined;

/**
 * Deletes the stored files that a saved change no longer uses. A file that cannot be deleted only
 * takes space, so it does not make the change fail.
 */
export async function deleteReplacedFiles(before: FileKey[], after: FileKey[]) {
  const replaced = before.filter((key) => key && !after.includes(key)) as string[];
  await Promise.allSettled(
    replaced.map((key) => browserApi.DELETE("/api/v1/storage/files", { body: { key } })),
  );
}
