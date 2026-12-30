/** What Next.js accepts as a tag. */
const MAX_TAG_LENGTH = 256;

/** Marks everything kept that shows more than one course. */
export const COURSES_TAG = "courses";

/** Marks what is kept of one course. No course has a slug too long for a tag: `undefined`. */
export function courseTag(slug: string): string | undefined {
  const tag = `course:${slug}`;
  return tag.length > MAX_TAG_LENGTH ? undefined : tag;
}
