import { getReturnPages } from "@/features/auth/lib/auth-callback";

describe("getReturnPages", () => {
  it("leads back to the visitor's language, and to the sign-in page after a failure", () => {
    expect(getReturnPages("https://app.example.com/", "vi")).toEqual({
      returnTo: "https://app.example.com/vi",
      errorReturnTo: "https://app.example.com/vi/login",
    });
  });
});
