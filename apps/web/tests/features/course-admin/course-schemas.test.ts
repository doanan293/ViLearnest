import {
  courseSchema,
  lessonSchema,
  nameSchema,
  slugSource,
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

describe("slugSource", () => {
  it("uses the Vietnamese title when there is no English title", () => {
    expect(slugSource("", "Khóa học AI")).toBe("Khóa học AI");
  });

  it("prefers the English title", () => {
    expect(slugSource("AI course", "Khóa")).toBe("AI course");
  });
});
