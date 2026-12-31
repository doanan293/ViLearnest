import {
  courseSchema,
  lessonSchema,
  makeSlug,
  nameSchema,
} from "@/features/course-admin/lib/course-schemas";

const course = {
  titleEn: "",
  titleVi: "",
  smallDescriptionEn: "",
  smallDescriptionVi: "",
  descriptionEn: "",
  descriptionVi: "",
  fileKey: "cover.png",
  price: 10,
  duration: 5,
  level: "Beginner",
  category: "Development",
  slug: "khoa-a",
  status: "Draft",
};

describe("bilingual course schemas", () => {
  it("accepts a course with only a Vietnamese title", () => {
    expect(courseSchema.safeParse({ ...course, titleVi: "Khóa A" }).success).toBe(true);
  });

  it.each(["price", "duration"])("rejects a %s with decimals, on its field", (name) => {
    const result = courseSchema.safeParse({ ...course, titleVi: "Khóa A", [name]: "49.5" });

    expect(result.error?.issues).toMatchObject([{ path: [name], message: "wholeNumber" }]);
  });

  it("accepts a free course, but not an empty price", () => {
    const read = (price: unknown) =>
      courseSchema.safeParse({ ...course, titleVi: "Khóa A", price });

    expect(read("0").data?.price).toBe(0);
    for (const price of ["", undefined, "-1"]) {
      expect(read(price).error?.issues).toMatchObject([{ path: ["price"], message: "price" }]);
    }
  });

  it("rejects a price that Stripe cannot charge", () => {
    const read = (price: number) => courseSchema.safeParse({ ...course, titleVi: "Khóa A", price });

    expect(read(999_999).success).toBe(true);
    expect(read(1_000_000).error?.issues).toMatchObject([{ message: "priceMax:999999" }]);
  });

  it("rejects a course with no title in either language on titleEn", () => {
    const result = courseSchema.safeParse(course);

    expect(result.success).toBe(false);
    expect(result.error?.issues[0]?.path).toEqual(["titleEn"]);
  });

  it("accepts a chapter named only in Vietnamese", () => {
    expect(
      nameSchema.safeParse({
        nameEn: "",
        nameVi: "Chương 1",
      }).success,
    ).toBe(true);
  });

  it("rejects a lesson without a name in either language", () => {
    const result = lessonSchema.safeParse({
      nameEn: "",
      nameVi: "",
      descriptionEn: "",
      descriptionVi: "",
      videoKey: "",
      thumbnailKey: "",
    });

    expect(result.success).toBe(false);
    expect(result.error?.issues[0]?.path).toEqual(["nameEn"]);
  });
});

describe("the slug of a course", () => {
  it.each([
    ["", "Khóa học AI", "khoa-hoc-ai"],
    ["AI course", "Khóa", "ai-course"],
    ["C/C++ basics?", "", "cc-basics"],
    ["  Rust -- the   basics. ", "", "rust-the-basics"],
    ["Node.js_2026", "", "nodejs2026"],
    ["", "Đường đi: ưu tiên", "duong-di-uu-tien"],
    ["\u65e5\u672c", "", ""],
  ])("is made from %p or %p", (titleEn, titleVi, slug) => {
    expect(makeSlug(titleEn, titleVi)).toBe(slug);
  });

  it("is not longer than the API accepts, and does not end with a hyphen", () => {
    const slug = makeSlug(`${"a".repeat(99)} b`, "");
    expect(slug).toBe("a".repeat(99));
  });

  it.each([
    ["ai", "tooShort:3"],
    ["what-is-ai?", "slug"],
    ["c/c++", "slug"],
    ["Learn-Rust", "slug"],
    ["a--b", "slug"],
    ["-abc", "slug"],
    ["abc-", "slug"],
    ["node.js", "slug"],
    ["a".repeat(101), "tooLong:100"],
  ])("cannot be %p", (slug, message) => {
    const result = courseSchema.shape.slug.safeParse(slug);
    expect(result.error?.issues[0]?.message).toBe(message);
  });

  it("can be words with hyphens", () => {
    expect(courseSchema.shape.slug.safeParse("learn-rust-2").success).toBe(true);
  });
});
