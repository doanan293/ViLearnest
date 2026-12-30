import type { SocialSignInBody } from "@vilearnest/api-client";
import type { Locale } from "@/i18n/pathname";

/** The pages that Google or GitHub lead back to, in the visitor's language. */
export function getReturnPages(
  origin: string,
  locale: Locale,
): Pick<SocialSignInBody, "returnTo" | "errorReturnTo"> {
  const home = `${origin.replace(/\/+$/, "")}/${locale}`;
  return { returnTo: home, errorReturnTo: `${home}/login` };
}
