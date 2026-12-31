import type { ProfileBody } from "@vilearnest/api-client";
import { z } from "zod";

/** What the form offers. Older profiles can hold something else, which stays. */
export const profileGenderOptions = ["Male", "Female"] as const;

/** The most characters that the API accepts. A test compares them with the API's document. */
const MAX_LENGTH = {
  name: 100,
  image: 500,
  date: 20,
  gender: 40,
  phone: 30,
  place: 100,
  addressLine: 240,
  bio: 500,
  url: 240,
  occupation: 120,
  organization: 160,
};

const nullableText = (max: number) =>
  z
    .string()
    .nullish()
    .transform((value) => value?.trim() || null)
    .refine((value) => !value || value.length <= max, {
      message: `tooLong:${max}`,
    });

const nullableUrl = nullableText(MAX_LENGTH.url).transform((value, context) => {
  if (!value) return null;
  const address = /^https?:\/\//i.test(value) ? value : `https://${value}`;
  const href = URL.canParse(address) ? new URL(address).href : null;
  // Letters such as "ộ" get longer in an address.
  if (href && href.length <= MAX_LENGTH.url) return href;
  context.addIssue({ code: "custom", message: href ? `tooLong:${MAX_LENGTH.url}` : "link" });
  return z.NEVER;
});

/** The profile form. Its output is the body of the request. */
export const profileSchema = z.object({
  name: z
    .string()
    .trim()
    .min(1, { message: "required" })
    .max(MAX_LENGTH.name, { message: `tooLong:${MAX_LENGTH.name}` }),
  image: nullableText(MAX_LENGTH.image),
  dateOfBirth: nullableText(MAX_LENGTH.date).refine(
    (value) => !value || new Date(`${value}T00:00:00.000Z`).getTime() <= Date.now(),
    { message: "dateInFuture" },
  ),
  gender: nullableText(MAX_LENGTH.gender),
  phoneNumber: nullableText(MAX_LENGTH.phone).refine(
    (value) => !value || /^\+?[0-9][0-9\s().-]{7,28}$/.test(value),
    { message: "phone" },
  ),
  country: nullableText(MAX_LENGTH.place),
  province: nullableText(MAX_LENGTH.place),
  district: nullableText(MAX_LENGTH.place),
  ward: nullableText(MAX_LENGTH.place),
  addressLine: nullableText(MAX_LENGTH.addressLine),
  bio: nullableText(MAX_LENGTH.bio),
  facebookUrl: nullableUrl,
  linkedinUrl: nullableUrl,
  githubUrl: nullableUrl,
  websiteUrl: nullableUrl,
  occupation: nullableText(MAX_LENGTH.occupation),
  organization: nullableText(MAX_LENGTH.organization),
  education: nullableText(MAX_LENGTH.organization),
}) satisfies z.ZodType<ProfileBody>;

export type ProfileSchemaInput = z.input<typeof profileSchema>;
export type ProfileSchemaType = z.infer<typeof profileSchema>;
