/** Where the owner of a new account proves that `email` is theirs. */
export function verifyEmailPage(email: string) {
  return { pathname: "/verify-request", query: { email, type: "signup" } };
}
