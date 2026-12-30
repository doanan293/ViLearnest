import type { Actor, RunRef } from "./types.js";

/** The ids that belong to one run, and to no other. */
export function makeIds(ref: RunRef) {
  const prefix = `bruno-${ref.suite}-${ref.runId.replaceAll("-", "")}`;
  const slug = (name: string) => `${prefix}-${name}`;
  return {
    admin: `${prefix}-admin`,
    learnerA: `${prefix}-learner-a`,
    learnerB: `${prefix}-learner-b`,
    publishedCourse: `${prefix}-published-course`,
    publishedSlug: slug("published-course"),
    draftCourse: `${prefix}-draft-course`,
    draftSlug: slug("draft-course"),
    archivedCourse: `${prefix}-archived-course`,
    archivedSlug: slug("archived-course"),
    activeCourse: `${prefix}-active-course`,
    activeSlug: slug("active-course"),
    activeChapter: `${prefix}-active-chapter`,
    activeLesson: `${prefix}-active-lesson`,
    pendingCourse: `${prefix}-pending-course`,
    pendingSlug: slug("pending-course"),
    pendingChapter: `${prefix}-pending-chapter`,
    pendingLesson: `${prefix}-pending-lesson`,
    unenrolledCourse: `${prefix}-unenrolled-course`,
    unenrolledSlug: slug("unenrolled-course"),
    unenrolledChapter: `${prefix}-unenrolled-chapter`,
    unenrolledLesson: `${prefix}-unenrolled-lesson`,
    chapterA: `${prefix}-chapter-a`,
    chapterB: `${prefix}-chapter-b`,
    lessonA: `${prefix}-lesson-a`,
    lessonB: `${prefix}-lesson-b`,
  };
}

const EMAIL_SUFFIXES: Record<Actor, string> = {
  admin: "admin",
  learnerA: "learner-a",
  learnerB: "learner-b",
};

/** The email that is reserved for an actor of one run. */
export function makeEmail(ref: RunRef, actor: Actor) {
  const scope = ref.runId.replaceAll("-", "");
  return `bruno-${ref.suite}-${scope}-${EMAIL_SUFFIXES[actor]}@example.com`;
}
