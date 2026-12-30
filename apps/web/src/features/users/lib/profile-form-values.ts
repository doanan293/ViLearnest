import type { UserProfile } from "@vilearnest/api-client";
import { type ProfileSchemaType, profileGenderOptions } from "./profile-schema";

const ISO_DATE_LENGTH = "2026-01-31".length;

const EMPTY_DETAILS = {
  dateOfBirth: null,
  gender: null,
  phoneNumber: null,
  country: null,
  province: null,
  district: null,
  ward: null,
  addressLine: null,
  bio: null,
  facebookUrl: null,
  linkedinUrl: null,
  githubUrl: null,
  websiteUrl: null,
  occupation: null,
  organization: null,
  education: null,
} satisfies Omit<ProfileSchemaType, "name" | "image">;

/** The gender as the form knows it; anything else counts as not chosen. */
export function toGender(gender: string | null | undefined): ProfileSchemaType["gender"] {
  return profileGenderOptions.find((option) => option === gender) ?? null;
}

/** What the form shows at first. */
export function toFormValues({ image, name, profile }: UserProfile): ProfileSchemaType {
  if (!profile) return { ...EMPTY_DETAILS, name, image };
  const { phoneVerified: _, ...details } = profile;
  return {
    ...details,
    name,
    image,
    dateOfBirth: details.dateOfBirth?.slice(0, ISO_DATE_LENGTH) ?? null,
    gender: toGender(details.gender),
  };
}

/** A date like "2026-01-31" as midnight on this computer, which is what a calendar needs. */
export function parseDay(value: string | null | undefined): Date | undefined {
  const [year, month, day] = (value ?? "").split("-").map(Number);
  return year && month && day ? new Date(year, month - 1, day) : undefined;
}

/** The opposite of `parseDay`. */
export function formatDay(date: Date): string {
  const twoDigits = (part: number) => `${part}`.padStart(2, "0");
  return `${date.getFullYear()}-${twoDigits(date.getMonth() + 1)}-${twoDigits(date.getDate())}`;
}
