import { readFileSync } from "node:fs";
import { join } from "node:path";
import { PASSWORD_LENGTH } from "@/features/auth/lib/schemas";
import { profileSchema } from "@/features/users/lib/profile-schema";

jest.mock("@/i18n/navigation", () => ({}));

describe("profileSchema", () => {
  it("normalizes optional empty strings to null", () => {
    const result = profileSchema.parse({
      name: "An Nguyen",
      phoneNumber: "",
      facebookUrl: "",
    });

    expect(result.phoneNumber).toBeNull();
    expect(result.facebookUrl).toBeNull();
  });

  it("rejects future dates of birth", () => {
    expect(() => profileSchema.parse({ name: "An Nguyen", dateOfBirth: "2999-01-01" })).toThrow();
  });

  it("keeps a gender that the form does not offer", () => {
    for (const gender of ["Male", "Female", "Other"]) {
      expect(profileSchema.parse({ name: "An Nguyen", gender }).gender).toBe(gender);
    }
  });

  it("measures a link as it will be sent", () => {
    const result = profileSchema.safeParse({
      name: "An Nguyen",
      websiteUrl: `a.vn/${"\u1ed9".repeat(100)}`,
    });

    expect(result.error?.issues[0]).toMatchObject({ path: ["websiteUrl"], message: "tooLong:240" });
  });

  it("normalizes social links with missing protocol", () => {
    const result = profileSchema.parse({ name: "An Nguyen", githubUrl: "github.com/andv" });

    expect(result.githubUrl).toBe("https://github.com/andv");
  });

  it("keeps an invalid link in the form instead of crashing", () => {
    const result = profileSchema.safeParse({ name: "An Nguyen", websiteUrl: "http://" });

    expect(result.success).toBe(false);
    expect(result.error?.issues[0]?.path).toEqual(["websiteUrl"]);
  });
});

type Limits = { minLength?: number; maxLength?: number };

describe("limits of the forms and the API's document", () => {
  // The API's document is a file, not code to import.
  const openapi = JSON.parse(
    readFileSync(join(process.cwd(), "../backend/openapi.json"), "utf8"),
  ) as { components: { schemas: Record<string, { properties: Record<string, Limits> }> } };
  const { ProfileBody, ResetPasswordBody, SignUpBody } = openapi.components.schemas;
  const text: Record<string, (length: number) => string> = {
    facebookUrl: (length) => "https://a.vn/".padEnd(length, "a"),
    linkedinUrl: (length) => "https://a.vn/".padEnd(length, "a"),
    githubUrl: (length) => "https://a.vn/".padEnd(length, "a"),
    websiteUrl: (length) => "https://a.vn/".padEnd(length, "a"),
  };
  const limits = Object.entries(ProfileBody?.properties ?? {}).flatMap(([field, schema]) =>
    schema.maxLength !== undefined && !["dateOfBirth", "phoneNumber"].includes(field)
      ? [{ field, max: schema.maxLength }]
      : [],
  );

  it("covers the fields of the profile", () => {
    expect(limits.length).toBeGreaterThan(10);
  });

  it.each(limits)("accepts $field up to $max characters", ({ field, max }) => {
    const make = text[field] ?? ((length: number) => "a".repeat(length));
    const isValid = (length: number) =>
      profileSchema.safeParse({ name: "An Nguyen", [field]: make(length) }).success;

    expect(isValid(max)).toBe(true);
    expect(isValid(max + 1)).toBe(false);
  });

  it.each([SignUpBody, ResetPasswordBody])("agrees on the length of a password", (body) => {
    expect(body?.properties.password).toMatchObject({
      minLength: PASSWORD_LENGTH.min,
      maxLength: PASSWORD_LENGTH.max,
    });
  });
});
