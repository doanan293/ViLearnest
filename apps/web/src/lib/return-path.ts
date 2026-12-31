const HOME = "/";
const PARAMETER = "next";
const ANY_ORIGIN = "https://this-site.invalid";

/** The part of an address that names the page to go back to. Nothing for the home page. */
export function returnQuery(path: string): { next?: string } {
  return path === HOME ? {} : { [PARAMETER]: path };
}

function withQuery(page: string, query: Record<string, string>) {
  const text = new URLSearchParams(query).toString();
  return text ? `${page}?${text}` : page;
}

/** The sign-in page, which leads to `path` afterwards. A path has no language. */
export function loginPage(path: string, tab?: "signup") {
  return withQuery("/login", { ...(tab ? { tab } : {}), ...returnQuery(path) });
}

/** The page for a forgotten password, which leads back to signing in. */
export function forgotPasswordPage(path: string) {
  return withQuery("/forgot-password", returnQuery(path));
}

/**
 * Reads the page to go back to from the query of an address. Everybody can write such an address,
 * so only pages of this site count; anything else is the home page.
 */
export function readReturnPath(search: string): string {
  const path = new URLSearchParams(search).get(PARAMETER) ?? "";
  if (!path.startsWith("/") || !URL.canParse(path, ANY_ORIGIN)) return HOME;
  const { hash, origin, pathname, search: query } = new URL(path, ANY_ORIGIN);
  const isOurs = origin === ANY_ORIGIN && !pathname.startsWith("//");
  return isOurs ? `${pathname}${query}${hash}` : HOME;
}
