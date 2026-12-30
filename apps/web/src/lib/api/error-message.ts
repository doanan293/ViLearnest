import { ApiError } from "@vilearnest/api-client";

/** The texts of the `errors` namespace, as `useTranslations("errors")` returns them. */
export interface Translator {
  (key: string): string;
  has(key: string): boolean;
}

/** Tells the visitor what went wrong, in their language. `t` reads the `errors` namespace. */
export function errorMessage(error: unknown, t: Translator): string {
  if (error instanceof ApiError) return errorCodeMessage(error.code, t);
  return t("unexpected");
}

/** The same for a code alone, like the one that a failed Google sign-in puts into the address. */
export function errorCodeMessage(code: string, t: Translator): string {
  const key = `codes.${code}`;
  // An API that is newer than this page can answer codes that have no text yet.
  return t.has(key) ? t(key) : t("unexpected");
}
