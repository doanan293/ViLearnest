import { returnQuery } from "@/lib/return-path";

/** Where the owner of a new account proves that `email` is theirs, and which page follows. */
export function verifyEmailPage(email: string, next: string) {
  return { pathname: "/verify-request", query: { email, type: "signup", ...returnQuery(next) } };
}
