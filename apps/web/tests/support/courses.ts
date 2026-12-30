import type {
  AdminChapter,
  AdminCourse,
  AdminLessonItem,
  CourseSummary,
  LearnerCourse,
  LessonPage,
} from "@vilearnest/api-client";

export function createCourseSummary(changes: Partial<CourseSummary> = {}): CourseSummary {
  return {
    id: "course-1",
    title: "AI Fast",
    fileKey: "cover.png",
    price: 0,
    duration: 10,
    level: "Beginner",
    category: "Development",
    smallDescription: "Short course description",
    slug: "ai-fast",
    ...changes,
  };
}

/** A course with one chapter and two lessons, none of them completed. */
export function createLearnerCourse(): LearnerCourse {
  return {
    ...createCourseSummary(),
    chapters: [
      {
        id: "chapter-1",
        title: "Chapter 1",
        position: 1,
        lessons: [
          { id: "lesson-1", title: "Lesson 1", position: 1, completed: false },
          { id: "lesson-2", title: "Lesson 2", position: 2, completed: false },
        ],
      },
    ],
  };
}

export function createLessonPage(): LessonPage {
  return {
    id: "lesson-1",
    title: "Lesson 1",
    description: null,
    thumbnailKey: null,
    videoKey: null,
    position: 1,
    completed: false,
    chapter: { id: "chapter-1", title: "Chapter 1" },
    course: { id: "course-1", slug: "ai-fast", title: "AI Fast" },
  };
}

const titles = { title: "Title", titleEn: "Title", titleVi: "Tên" };

export function createAdminLessonItem(changes: Partial<AdminLessonItem> = {}): AdminLessonItem {
  return { id: "lesson-1", position: 0, ...titles, ...changes };
}

export function createAdminChapter(changes: Partial<AdminChapter> = {}): AdminChapter {
  return { id: "chapter-1", position: 0, lessons: [], ...titles, ...changes };
}

export function createAdminCourse(changes: Partial<AdminCourse> = {}): AdminCourse {
  const { smallDescription: _, ...summary } = createCourseSummary();
  return {
    ...summary,
    ...titles,
    status: "Draft",
    smallDescriptionEn: "Short",
    smallDescriptionVi: "Ngắn",
    descriptionEn: null,
    descriptionVi: null,
    chapters: [],
    ...changes,
  };
}
