import { loginPage, readReturnPath } from "@/lib/return-path";

describe("the page to go back to after signing in", () => {
  it("is part of the address of the sign-in page", () => {
    expect(loginPage("/courses/ai-fast")).toBe("/login?next=%2Fcourses%2Fai-fast");
    expect(loginPage("/courses/ai-fast", "signup")).toBe(
      "/login?tab=signup&next=%2Fcourses%2Fai-fast",
    );
    expect(loginPage("/")).toBe("/login");
    expect(loginPage("/", "signup")).toBe("/login?tab=signup");
  });

  it.each(["/courses/ai-fast", "/dashboard?x=1#top"])("can be %s", (path) => {
    expect(readReturnPath(`?next=${encodeURIComponent(path)}`)).toBe(path);
  });

  it.each([
    "",
    "courses",
    "https://evil.example/",
    "//evil.example",
    "/\\evil.example",
    "\\\\evil.example",
    "/\t/evil.example",
    "/.//evil.example",
    "javascript:alert(1)",
  ])("is the home page instead of %p", (path) => {
    expect(readReturnPath(`?next=${encodeURIComponent(path)}`)).toBe("/");
  });

  it("is the home page when the address names none", () => {
    expect(readReturnPath("")).toBe("/");
  });
});
