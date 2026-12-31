import { readFileSync } from "node:fs";
import { join } from "node:path";
import { courseSchema, nameSchema } from "@/features/course-admin/lib/course-schemas";

type Limits = { minLength?: number; maxLength?: number; minimum?: number; maximum?: number };

// The API's document is a file, not code to import.
const openapi = JSON.parse(
  readFileSync(join(process.cwd(), "../backend/openapi.json"), "utf8"),
) as {
  components: { schemas: Record<string, { properties: Record<string, Limits> }> };
};

function limitsOf(body: string, field: string) {
  const limits = openapi.components.schemas[body]?.properties[field];
  if (!limits) throw new Error(`The API has no ${body}.${field}`);
  return limits;
}

const course = {
  titleEn: "Rust",
  titleVi: "",
  smallDescriptionEn: "",
  smallDescriptionVi: "",
  descriptionEn: "",
  descriptionVi: "",
  fileKey: "courses/a.png",
  price: 0,
  duration: 1,
  level: "Beginner",
  category: "Design",
  slug: "rust",
  status: "Draft",
};

describe("limits of the course forms and the API's document", () => {
  it.each(["titleEn", "titleVi", "smallDescriptionEn", "smallDescriptionVi", "slug"])(
    "agree on the length of %s",
    (field) => {
      const { maxLength = 0 } = limitsOf("CourseBody", field);
      const accepts = (length: number) =>
        courseSchema.safeParse({ ...course, [field]: "a".repeat(length) }).success;
      expect([accepts(maxLength), accepts(maxLength + 1)]).toEqual([true, false]);
    },
  );

  it.each(["price", "duration"])("agree on the values of %s", (field) => {
    const { maximum = 0, minimum = 0 } = limitsOf("CourseBody", field);
    const accepts = (value: number) =>
      courseSchema.safeParse({ ...course, [field]: value }).success;
    const values = [minimum - 1, minimum, maximum, maximum + 1];
    expect(values.map(accepts)).toEqual([false, true, true, false]);
  });

  it("agree on the length of names and the shortest slug", () => {
    const { maxLength = 0 } = limitsOf("NameBody", "nameEn");
    const accepts = (nameEn: string) => nameSchema.safeParse({ nameEn, nameVi: "" }).success;
    expect([accepts("a".repeat(maxLength)), accepts("a".repeat(maxLength + 1))]).toEqual([
      true,
      false,
    ]);
    const { minLength = 0 } = limitsOf("CourseBody", "slug");
    const slugs = [minLength - 1, minLength].map((length) => "a".repeat(length));
    expect(slugs.map((slug) => courseSchema.safeParse({ ...course, slug }).success)).toEqual([
      false,
      true,
    ]);
  });
});
