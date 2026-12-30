import { ApiError, createApiClient } from "@vilearnest/api-client";
import { type NextRequest, NextResponse } from "next/server";
import createIntlMiddleware from "next-intl/middleware";
import { getLocaleFromPathname, stripLocaleFromPathname } from "@/i18n/pathname";
import { routing } from "@/i18n/routing";
import { CLIENT_ADDRESS_HEADER, signClientAddress } from "@/lib/api/client-address";
import { serverApiUrl } from "@/lib/api/server-url";
import { HttpStatus } from "@/lib/constants/http";
import { env } from "@/lib/env";

const ADMIN_PAGES = /^\/admin(\/|$)/;

const intlMiddleware = createIntlMiddleware(routing);
const api = createApiClient({ baseUrl: serverApiUrl, fetch: (request) => fetch(request) });

export const config = {
  matcher: [
    "/api/v1/:path*",
    "/api/auth/:path*",
    "/((?!_next/static|_next/image|favicon.ico|api|.*\\..*).*)",
  ],
};

export default async function proxy(request: NextRequest) {
  const { pathname } = request.nextUrl;
  if (pathname.startsWith("/api/")) return forwardToApi(request);

  const locale = getLocaleFromPathname(pathname);
  const isAdminPage = locale && ADMIN_PAGES.test(stripLocaleFromPathname(pathname));
  if (isAdminPage && (await isSignedOut(request))) {
    return NextResponse.redirect(new URL(`/${locale}/login`, request.url));
  }
  return intlMiddleware(request);
}

/**
 * Keeps the API on the web's own domain, so that its cookie belongs to this domain. Without
 * `INTERNAL_API_URL`, as in local work, the browser calls the API itself.
 */
function forwardToApi(request: NextRequest) {
  if (!env.INTERNAL_API_URL) return NextResponse.next();
  const { pathname, search } = request.nextUrl;
  return NextResponse.rewrite(new URL(`${pathname}${search}`, env.INTERNAL_API_URL), {
    request: { headers: withSignedAddress(request.headers) },
  });
}

function withSignedAddress(incoming: Headers) {
  const headers = new Headers(incoming);
  headers.delete(CLIENT_ADDRESS_HEADER);
  const address = signClientAddress(incoming, env.PROXY_SHARED_SECRET);
  if (address) headers.set(CLIENT_ADDRESS_HEADER, address);
  return headers;
}

/** Only turns visitors away early. The API checks the role on every call. */
async function isSignedOut(request: NextRequest) {
  try {
    await api.GET("/api/v1/auth/session", {
      headers: { cookie: request.headers.get("cookie") ?? "" },
    });
    return false;
  } catch (error) {
    return error instanceof ApiError && error.status === HttpStatus.UNAUTHORIZED;
  }
}
