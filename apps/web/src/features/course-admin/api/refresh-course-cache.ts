"use server";
import { updateTag } from "next/cache";
import { z } from "zod";
import { getServerApi } from "@/lib/api/server";
import { COURSES_TAG, courseTag } from "@/lib/course-cache-tags";

/** A change concerns one course, which can have had another slug before. */
const slugsSchema = z.array(z.string()).max(2);

/**
 * Makes the next visitor see a change to these courses. Anybody can call a Server Action, so it
 * asks who is calling and checks what was sent.
 */
export async function refreshCourseCache(slugs: string[]): Promise<void> {
  const changed = slugsSchema.parse(slugs);
  const api = await getServerApi();
  const { user } = await api.GET("/api/v1/auth/session");
  if (user.role !== "admin") throw new Error("Only an admin can refresh the courses");

  updateTag(COURSES_TAG);
  for (const slug of changed) {
    const tag = courseTag(slug);
    if (tag) updateTag(tag);
  }
}
