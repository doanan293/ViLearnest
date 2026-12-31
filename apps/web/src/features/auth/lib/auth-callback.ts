import type { SocialSignInBody } from "@vilearnest/api-client";
import type { Locale } from "@/i18n/pathname";
import { loginPage } from "@/lib/return-path";

/** The pages that Google or GitHub lead back to, in the visitor's language. `path` has none. */
export function getReturnPages(
  origin: string,
  locale: Locale,
  path: string,
): Pick<SocialSignInBody, "returnTo" | "errorReturnTo"> {
  const home = `${origin.replace(/\/+$/, "")}/${locale}`;
  return {
    returnTo: path === "/" ? home : `${home}${path}`,
    errorReturnTo: `${home}${loginPage(path)}`,
  };
}
