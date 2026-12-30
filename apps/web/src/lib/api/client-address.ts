import "server-only";
import { createHmac } from "node:crypto";

/** The API trusts this header only with our signature. */
export const CLIENT_ADDRESS_HEADER = "x-client-address";

const MILLISECONDS = 1000;

/**
 * Tells the API who the visitor is, because it only sees this server. Vercel sets
 * `x-forwarded-for` itself, so a visitor cannot choose the address there.
 *
 * @returns the address, the time and their signature, or `null` when the address is unknown
 */
export function signClientAddress(
  headers: Headers,
  secret: string,
  now = Date.now(),
): string | null {
  const address = headers.get("x-forwarded-for")?.split(",")[0]?.trim();
  if (!address) return null;
  const signed = `${address} ${Math.floor(now / MILLISECONDS)}`;
  const signature = createHmac("sha256", secret).update(signed).digest("hex");
  return `${signed} ${signature}`;
}
