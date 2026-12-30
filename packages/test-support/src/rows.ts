import type { TestDatabase } from "./database.ts";

const CENTS = 100;
const PAID_PRICE = 49;
const COURSE_HOURS = 30;

/** Somebody who can sign in. */
export type Actor = { id: string; email: string; password: string };
/** The people of a fixture. */
export type ActorName = "admin" | "learnerA" | "learnerB";

type Row = Record<string, string | number | boolean | null>;
type Rows = Record<Table, Row[]>;
/** In the order that foreign keys need. */
const TABLES = [
  "user",
  "account",
  "user_profile",
  "Course",
  "Chapter",
  "Lesson",
  "Enrollment",
  "LessonProgess",
] as const;
type Table = (typeof TABLES)[number];

const ACTORS = ["admin", "learnerA", "learnerB"] as const;
const COURSES = [
  { name: "published", title: "Published", status: "Published", price: 0 },
  { name: "draft", title: "Draft", status: "Draft", price: 0 },
  { name: "archived", title: "Archived", status: "Archived", price: 0 },
  { name: "active", title: "Active Course", status: "Published", price: 0 },
  { name: "pending", title: "Pending Course", status: "Published", price: PAID_PRICE },
  { name: "unenrolled", title: "Unenrolled Course", status: "Published", price: 0 },
] as const;
const CHAPTERS = [
  { chapter: "chapterA", lesson: "lessonA", title: "A", course: "publishedCourse", position: 1 },
  { chapter: "chapterB", lesson: "lessonB", title: "B", course: "publishedCourse", position: 2 },
  ...(["active", "pending", "unenrolled"] as const).map((name) => ({
    chapter: `${name}Chapter`,
    lesson: `${name}Lesson`,
    title: name,
    course: `${name}Course`,
    position: 1,
  })),
];

type RowsInput = {
  actors: Record<ActorName, Actor>;
  /** The id of every actor, course, chapter and lesson, and the slug of every course. */
  ids: Record<string, string>;
  passwordHash: string;
  /** The folder of the course files, which do not exist. */
  assetPrefix: string;
  /** Leaves out learner A, who will sign up. */
  omitLearnerA?: boolean;
  /** Gives both learners the archived course. */
  includeArchivedEnrollments?: boolean;
};

/** Makes the rows of a small school: three people and six courses, each in another state. */
export function buildRows(input: RowsInput): Rows {
  const id = (name: string) => required(input.ids, name);
  const actors = ACTORS.filter((name) => name !== "learnerA" || !input.omitLearnerA);
  const content = courseRows(id, input);
  return {
    user: actors.map((name) => ({
      id: input.actors[name].id,
      name: name === "admin" ? "Bruno Run Admin" : `Bruno ${name}`,
      email: input.actors[name].email,
      emailVerified: true,
      role: name === "admin" ? "admin" : "user",
    })),
    account: actors.map((name) => ({
      id: `${input.actors[name].id}-credential`,
      accountId: input.actors[name].id,
      providerId: "credential",
      userId: input.actors[name].id,
      password: input.passwordHash,
    })),
    user_profile: actors.map((name) => ({ userId: input.actors[name].id, phoneVerified: false })),
    ...content,
    Enrollment: enrollments(input, id).filter(
      (row) => !input.omitLearnerA || row.userId !== input.actors.learnerA.id,
    ),
    LessonProgess: input.omitLearnerA
      ? []
      : [
          {
            id: `${id("activeLesson")}-progress-a`,
            userId: input.actors.learnerA.id,
            lessonId: id("activeLesson"),
            completed: false,
          },
        ],
  };
}

/** Writes the rows in one transaction, which a caller can make part of a larger one. */
export async function insertRows(database: TestDatabase, rows: Rows): Promise<void> {
  for (const table of TABLES) {
    if (rows[table].length) await database`INSERT INTO ${database(table)} ${database(rows[table])}`;
  }
}

function courseRows(id: (name: string) => string, input: RowsInput) {
  return {
    Course: COURSES.map(({ name, title, status, price }) => ({
      id: id(`${name}Course`),
      ...titles(`Bruno ${title} Fixture`),
      descriptionEn: tipTapDocument(`Bruno ${title} Fixture`),
      smallDescriptionEn: `Bruno ${title} Fixture`,
      smallDescriptionVi: vietnamese(`Bruno ${title} Fixture`),
      fileKey: `${input.assetPrefix}/${name}Course.png`,
      price,
      duration: COURSE_HOURS,
      level: "Beginner",
      stripePriceId: `mock-price-${id(`${name}Course`)}`,
      category: "Testing",
      slug: id(`${name}Slug`),
      status,
      userId: input.actors.admin.id,
    })),
    Chapter: CHAPTERS.map(({ chapter, title, course, position }) => ({
      id: id(chapter),
      ...titles(`Chapter ${title}`),
      courseId: id(course),
      position,
    })),
    Lesson: CHAPTERS.map(({ chapter, lesson, title }) => ({
      id: id(lesson),
      ...titles(`Lesson ${title}`),
      chapterId: id(chapter),
      descriptionEn: tipTapDocument(`Lesson ${title}`),
      thumbnailKey: `${input.assetPrefix}/${id(lesson)}.png`,
      videoKey: `${input.assetPrefix}/${id(lesson)}.mp4`,
      position: 1,
    })),
  };
}

function enrollments(input: RowsInput, id: (name: string) => string) {
  const enroll = (course: string, learner: "learnerA" | "learnerB", price = 0) => ({
    id: `${id(course)}-enrollment-${learner === "learnerA" ? "a" : "b"}`,
    userId: input.actors[learner].id,
    courseId: id(course),
    // The old column holds dollars until the payment, the new one always cents.
    amount: price,
    amountMinor: price * CENTS,
    status: price > 0 ? "Pending" : "Active",
  });
  const archived = input.includeArchivedEnrollments
    ? [enroll("archivedCourse", "learnerA"), enroll("archivedCourse", "learnerB")]
    : [];
  return [
    enroll("activeCourse", "learnerA"),
    enroll("activeCourse", "learnerB"),
    enroll("pendingCourse", "learnerA", PAID_PRICE),
    ...archived,
  ];
}

function required(ids: Record<string, string>, name: string): string {
  const id = ids[name];
  if (!id) throw new Error(`The fixture has no id for ${name}`);
  return id;
}

/** The Vietnamese title is the English one with a mark, so that tests can tell them apart. */
function titles(title: string) {
  return { titleEn: title, titleVi: vietnamese(title) };
}

function vietnamese(text: string) {
  return `${text} (vi)`;
}

function tipTapDocument(text: string) {
  return JSON.stringify({
    type: "doc",
    content: [{ type: "paragraph", content: [{ type: "text", text }] }],
  });
}
