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

// Translatable text is optional per language; an empty string means "not translated yet".
const optionalTitle = z
  .string()
  .max(LENGTH.title.max, { message: "Title must be at most 100 characters long" })
  .refine((value) => value === "" || value.trim().length >= LENGTH.title.min, {
    message: "Title must be at least 3 characters long",
  });
const smallDescription = z.string().max(LENGTH.smallDescription.max, {
  message: "Small description must be at most 200 characters long",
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
        message: "Enter a title in English or Vietnamese",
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
    fileKey: z.string().min(1, { message: "File is required" }),
    price: z.coerce.number().min(1, { message: "Price must be a positive number" }),
    duration: z.coerce
      .number()
      .min(DURATION.min, { message: "Duration must be at least 1 hour" })
      .max(DURATION.max, { message: "Duration must be at most 500 hours" }),
    level: z.enum(courseLevels, { message: "Level is required" }),
    category: z.enum(courseCategories, { message: "Category is required" }),
    slug: z.string().min(LENGTH.slug.min, { message: "Slug must be at least 3 characters long" }),
    status: z.enum(courseStatus, { message: "Status is required" }),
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
