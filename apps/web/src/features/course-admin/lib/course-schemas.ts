import type { CourseBody, CourseSummary, NameBody } from "@vilearnest/api-client";
import { z } from "zod";

export const courseLevels = [
  "Beginner",
  "Intermediate",
  "Advanced",
] as const satisfies readonly CourseSummary["level"][];

export const courseStatus = [
  "Draft",
  "Published",
  "Archived",
] as const satisfies readonly CourseBody["status"][];

export const courseCategories = [
  "Development",
  "Business",
  "Finance & Accounting",
  "IT & Software",
  "Office Productivity",
  "Personal Development",
  "Design",
  "Marketing",
  "Health & Fitness",
  "Lifestyle",
  "Music",
  "Teaching & Academics",
] as const;

const LENGTH = { title: { min: 3, max: 100 }, smallDescription: { max: 200 }, slug: { min: 3 } };
const DURATION = { min: 1, max: 500 };
/** Whole dollars. The API refuses more, because Stripe cannot charge it. */
const MAX_PRICE = 999_999;

// Translatable text is optional per language; an empty string means "not translated yet".
const optionalTitle = z
  .string()
  .max(LENGTH.title.max, { message: `tooLong:${LENGTH.title.max}` })
  .refine((value) => value === "" || value.trim().length >= LENGTH.title.min, {
    message: `tooShort:${LENGTH.title.min}`,
  });
const smallDescription = z.string().max(LENGTH.smallDescription.max, {
  message: `tooLong:${LENGTH.smallDescription.max}`,
});

// Every course, chapter and lesson needs a title in at least one language; the error sits on the
// English field.
function requireOneTitle(enKey: string, viKey: string) {
  return (values: Record<string, unknown>, ctx: z.RefinementCtx) => {
    const en = String(values[enKey] ?? "").trim();
    const vi = String(values[viKey] ?? "").trim();
    if (!en && !vi) {
      ctx.addIssue({
        code: "custom",
        message: "titleRequired",
        path: [enKey],
      });
    }
  };
}

/** The text that a slug is made from. */
export function slugSource(titleEn?: string | null, titleVi?: string | null): string {
  return titleEn?.trim() ? titleEn : (titleVi ?? "");
}

/** The form of a course. Its output is the body of the request. */
export const courseSchema = z
  .object({
    titleEn: optionalTitle,
    titleVi: optionalTitle,
    smallDescriptionEn: smallDescription,
    smallDescriptionVi: smallDescription,
    descriptionEn: z.string(),
    descriptionVi: z.string(),
    fileKey: z.string().min(1, { message: "fileRequired" }),
    price: z.preprocess(
      // An empty field is not a free course.
      (value) => (value === "" ? undefined : value),
      z.coerce
        .number({ message: "price" })
        .int({ message: "wholeNumber" })
        .min(0, { message: "price" })
        .max(MAX_PRICE, { message: `priceMax:${MAX_PRICE}` }),
    ),
    duration: z.coerce
      .number()
      .int({ message: "wholeNumber" })
      .min(DURATION.min, { message: `hoursMin:${DURATION.min}` })
      .max(DURATION.max, { message: `hoursMax:${DURATION.max}` }),
    level: z.enum(courseLevels, { message: "required" }),
    category: z.enum(courseCategories, { message: "required" }),
    slug: z.string().min(LENGTH.slug.min, { message: `tooShort:${LENGTH.slug.min}` }),
    status: z.enum(courseStatus, { message: "required" }),
  })
  .superRefine(requireOneTitle("titleEn", "titleVi")) satisfies z.ZodType<CourseBody>;

const names = { nameEn: optionalTitle, nameVi: optionalTitle };

/** The form that names a new chapter or lesson. */
export const nameSchema = z
  .object(names)
  .superRefine(requireOneTitle("nameEn", "nameVi")) satisfies z.ZodType<NameBody>;

/** The form of a lesson. An empty text removes what was there. */
export const lessonSchema = z
  .object({
    ...names,
    descriptionEn: z.string(),
    descriptionVi: z.string(),
    videoKey: z.string(),
    thumbnailKey: z.string(),
  })
  .superRefine(requireOneTitle("nameEn", "nameVi"));

export type CourseSchemaType = z.infer<typeof courseSchema>;
export type NameSchemaType = z.infer<typeof nameSchema>;
export type LessonSchemaType = z.infer<typeof lessonSchema>;
