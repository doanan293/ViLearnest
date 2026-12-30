import { ApiError, type CourseDetail } from "@vilearnest/api-client";
import { cacheLife, cacheTag } from "next/cache";
import type { Locale } from "@/i18n/pathname";
import { publicApi } from "@/lib/api/public-server";
import { HttpStatus } from "@/lib/constants/http";
import { COURSES_TAG, courseTag } from "@/lib/course-cache-tags";

type PublicCourse = { ok: true; course: CourseDetail } | { ok: false; code: "COURSE_NOT_FOUND" };

/**
 * In seconds. The web renews what an admin changes at once; these are for changes made elsewhere.
 * Next.js leaves out of a prepared page whatever expires in less than five minutes.
 */
const COURSE_LIFE = { stale: 300, revalidate: 60, expire: 300 };
const NOT_FOUND: PublicCourse = { ok: false, code: "COURSE_NOT_FOUND" };

/** The published courses, kept for every visitor. */
export async function getPublishedCourses(locale: Locale) {
  "use cache";
  cacheLife(COURSE_LIFE);
  cacheTag(COURSES_TAG);
  return publicApi.GET("/api/v1/courses", { params: { query: { locale } } });
}

/** A published course, kept for every visitor. */
export async function getPublicCourse(slug: string, locale: Locale): Promise<PublicCourse> {
  const tag = courseTag(slug);
  return tag ? readCourse(slug, locale, tag) : NOT_FOUND;
}

/** Any other failure is thrown, because what is returned is kept. */
async function readCourse(slug: string, locale: Locale, tag: string): Promise<PublicCourse> {
  "use cache";
  cacheLife(COURSE_LIFE);
  cacheTag(tag);
  try {
    const course = await publicApi.GET("/api/v1/courses/by-slug/{slug}", {
      params: { path: { slug }, query: { locale } },
    });
    return { ok: true, course };
  } catch (error) {
    if (error instanceof ApiError && error.status === HttpStatus.NOT_FOUND) return NOT_FOUND;
    throw error;
  }
}
