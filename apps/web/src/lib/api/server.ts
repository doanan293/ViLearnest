import "server-only";
import { type ApiClient, ApiError, createApiClient } from "@vilearnest/api-client";
import { io } from "next/cache";
import { headers } from "next/headers";
import { notFound } from "next/navigation";
import { getLocale } from "next-intl/server";
import { redirect } from "@/i18n/navigation";
import { HttpStatus } from "@/lib/constants/http";
import { env } from "@/lib/env";
import { CLIENT_ADDRESS_HEADER, signClientAddress } from "./client-address";
import { serverApiUrl } from "./server-url";

/** Calls the API for the visitor of the current request: with their cookie and address. */
export async function getServerApi(): Promise<ApiClient> {
  const visitor = await headers();
  // What follows belongs to one visitor and one moment: never part of a page prepared in advance.
  await io();
  return createApiClient({
    baseUrl: serverApiUrl,
    fetch: (request) => fetch(request, { cache: "no-store" }),
    getHeaders: () => {
      const address = signClientAddress(visitor, env.PROXY_SHARED_SECRET);
      return {
        cookie: visitor.get("cookie") ?? "",
        ...(address ? { [CLIENT_ADDRESS_HEADER]: address } : {}),
      };
    },
  });
}

/**
 * Loads the data of a page that needs a signed-in visitor. Signed-out visitors go to the sign-in
 * page, and what is missing or not theirs becomes the 404 page. Any other error is thrown, so that
 * the page shows its error state instead of made-up or empty data.
 */
export async function loadForPage<T>(load: (api: ApiClient) => Promise<T>): Promise<T> {
  const api = await getServerApi();
  try {
    return await load(api);
  } catch (error) {
    if (!(error instanceof ApiError)) throw error;
    const locale = await getLocale();
    if (error.status === HttpStatus.UNAUTHORIZED) return redirect({ href: "/login", locale });
    if (error.code === "ADMIN_REQUIRED") return redirect({ href: "/not-admin", locale });
    const isHidden = error.status === HttpStatus.FORBIDDEN || error.status === HttpStatus.NOT_FOUND;
    if (isHidden) notFound();
    throw error;
  }
}
