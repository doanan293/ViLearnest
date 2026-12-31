import { getReturnPages } from "@/features/auth/lib/auth-callback";

describe("getReturnPages", () => {
  it("leads back to the visitor's language, and to the sign-in page after a failure", () => {
    expect(getReturnPages("https://app.example.com/", "vi", "/")).toEqual({
      returnTo: "https://app.example.com/vi",
      errorReturnTo: "https://app.example.com/vi/login",
    });
  });

  it("leads back to the page that asked to sign in", () => {
    expect(getReturnPages("https://app.example.com", "en", "/courses/ai-fast")).toEqual({
      returnTo: "https://app.example.com/en/courses/ai-fast",
      errorReturnTo: "https://app.example.com/en/login?next=%2Fcourses%2Fai-fast",
    });
  });
});
