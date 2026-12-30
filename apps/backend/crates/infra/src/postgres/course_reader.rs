//! Reads courses, chapters and lessons.

use std::collections::HashMap;

use async_trait::async_trait;
use backend_domain::{
    courses::{
        course::{
            Chapter, Course, CourseDetails, CourseLevel, CourseOutline, CourseStatus, Lesson,
            LessonTitle,
        },
        ports::{CourseReader, LessonReader},
    },
    error::AppError,
    ids::{ChapterId, CourseId, LessonId},
    locale::LocalizedText,
};
use sqlx::PgPool;

use super::rows::database_error;

/// Reads the tables `Course`, `Chapter` and `Lesson`.
#[derive(Clone, Debug)]
pub struct PgCourseReader {
    pool: PgPool,
}

impl PgCourseReader {
    /// Works on `pool`.
    #[must_use]
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Adds the chapters and lessons to a course.
    async fn outline(
        &self,
        course: Course,
        description: LocalizedText,
    ) -> Result<CourseOutline, AppError> {
        let id = course.id.as_str();
        let chapters = sqlx::query!(
            r#"SELECT id, "titleEn" AS en, "titleVi" AS vi, position FROM "Chapter"
               WHERE "courseId" = $1 ORDER BY position, "createdAt", id"#,
            id
        )
        .fetch_all(&self.pool)
        .await
        .map_err(database_error)?;
        let lessons = sqlx::query!(
            r#"SELECT l.id, l."titleEn" AS en, l."titleVi" AS vi, l.position,
                      l."chapterId" AS chapter_id
               FROM "Lesson" l JOIN "Chapter" c ON c.id = l."chapterId"
               WHERE c."courseId" = $1 ORDER BY l.position, l."createdAt", l.id"#,
            id
        )
        .fetch_all(&self.pool)
        .await
        .map_err(database_error)?;
        let mut by_chapter: HashMap<String, Vec<LessonTitle>> = HashMap::new();
        for row in lessons {
            by_chapter
                .entry(row.chapter_id)
                .or_default()
                .push(LessonTitle {
                    id: LessonId::new(row.id),
                    title: LocalizedText {
                        en: row.en,
                        vi: row.vi,
                    },
                    position: row.position,
                });
        }
        let chapters = chapters.into_iter().map(|row| Chapter {
            lessons: by_chapter.remove(&row.id).unwrap_or_default(),
            id: ChapterId::new(row.id),
            title: LocalizedText {
                en: row.en,
                vi: row.vi,
            },
            position: row.position,
        });
        Ok(CourseOutline {
            course,
            description,
            chapters: chapters.collect(),
        })
    }
}

/// What lists show.
struct CourseRow {
    id: String,
    title_en: Option<String>,
    title_vi: Option<String>,
    small_en: Option<String>,
    small_vi: Option<String>,
    file_key: String,
    price: i32,
    duration: i32,
    level: String,
    category: String,
    slug: String,
    status: String,
}

impl TryFrom<CourseRow> for Course {
    type Error = AppError;

    fn try_from(row: CourseRow) -> Result<Self, AppError> {
        let unknown = |name: &str| AppError::internal(format!("unknown course value {name}"));
        Ok(Self {
            id: CourseId::new(row.id),
            details: CourseDetails {
                title: LocalizedText {
                    en: row.title_en,
                    vi: row.title_vi,
                },
                small_description: LocalizedText {
                    en: row.small_en,
                    vi: row.small_vi,
                },
                file_key: row.file_key,
                price: row.price,
                duration: row.duration,
                level: CourseLevel::parse(&row.level).ok_or_else(|| unknown(&row.level))?,
                category: row.category,
                slug: row.slug,
                status: CourseStatus::parse(&row.status).ok_or_else(|| unknown(&row.status))?,
            },
        })
    }
}

/// The columns of a `CourseRow`, then the given end of the query.
macro_rules! select_courses {
    ($end:literal $(, $parameter:expr)*) => {
        sqlx::query_as!(
            CourseRow,
            r#"SELECT id, "titleEn" AS title_en, "titleVi" AS title_vi,
                      "smallDescriptionEn" AS small_en, "smallDescriptionVi" AS small_vi,
                      "fileKey" AS file_key, price, duration, level::text AS "level!", category,
                      slug, status::text AS "status!"
               FROM "Course" "# + $end
            $(, $parameter)*
        )
    };
}

fn courses(rows: Result<Vec<CourseRow>, sqlx::Error>) -> Result<Vec<Course>, AppError> {
    let rows = rows.map_err(database_error)?;
    rows.into_iter().map(Course::try_from).collect()
}

/// The courses with these ids, in no particular order.
pub(super) async fn find_courses(pool: &PgPool, ids: &[String]) -> Result<Vec<Course>, AppError> {
    let query = select_courses!("WHERE id = ANY($1)", ids);
    courses(query.fetch_all(pool).await)
}

#[async_trait]
impl CourseReader for PgCourseReader {
    async fn list_published(&self) -> Result<Vec<Course>, AppError> {
        courses(
            select_courses!(r#"WHERE status = 'Published' ORDER BY "createdAt" DESC, id"#)
                .fetch_all(&self.pool)
                .await,
        )
    }

    async fn list_all(&self) -> Result<Vec<Course>, AppError> {
        courses(
            select_courses!(r#"ORDER BY "createdAt" DESC, id"#)
                .fetch_all(&self.pool)
                .await,
        )
    }

    async fn list_recent(&self, limit: u32) -> Result<Vec<Course>, AppError> {
        let query = select_courses!(
            r#"ORDER BY "updatedAt" DESC, id LIMIT $1"#,
            i64::from(limit)
        );
        courses(query.fetch_all(&self.pool).await)
    }

    async fn find(&self, id: &CourseId) -> Result<Option<CourseOutline>, AppError> {
        let row = select_courses!("WHERE id = $1", id.as_str())
            .fetch_optional(&self.pool)
            .await
            .map_err(database_error)?;
        let Some(row) = row else {
            return Ok(None);
        };
        let description = sqlx::query_as!(
            LocalizedText,
            r#"SELECT "descriptionEn" AS en, "descriptionVi" AS vi FROM "Course" WHERE id = $1"#,
            row.id
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(database_error)?;
        self.outline(row.try_into()?, description.unwrap_or_default())
            .await
            .map(Some)
    }

    async fn find_by_slug(&self, slug: &str) -> Result<Option<CourseOutline>, AppError> {
        let id = sqlx::query_scalar!(r#"SELECT id FROM "Course" WHERE slug = $1"#, slug)
            .fetch_optional(&self.pool)
            .await
            .map_err(database_error)?;
        match id {
            Some(id) => CourseReader::find(self, &CourseId::new(id)).await,
            None => Ok(None),
        }
    }
}

#[async_trait]
impl LessonReader for PgCourseReader {
    async fn find(&self, id: &LessonId) -> Result<Option<Lesson>, AppError> {
        let row = sqlx::query!(
            r#"SELECT l.id, l."titleEn" AS title_en, l."titleVi" AS title_vi,
                      l."descriptionEn" AS description_en, l."descriptionVi" AS description_vi,
                      l."thumbnailKey" AS thumbnail_key, l."videoKey" AS video_key, l.position,
                      c.id AS chapter_id, c."titleEn" AS chapter_en, c."titleVi" AS chapter_vi,
                      c."courseId" AS course_id
               FROM "Lesson" l JOIN "Chapter" c ON c.id = l."chapterId" WHERE l.id = $1"#,
            id.as_str()
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(database_error)?;
        let Some(row) = row else {
            return Ok(None);
        };
        let course = select_courses!("WHERE id = $1", row.course_id)
            .fetch_optional(&self.pool)
            .await
            .map_err(database_error)?;
        let Some(course) = course else {
            return Ok(None);
        };
        Ok(Some(Lesson {
            id: LessonId::new(row.id),
            title: LocalizedText {
                en: row.title_en,
                vi: row.title_vi,
            },
            description: LocalizedText {
                en: row.description_en,
                vi: row.description_vi,
            },
            thumbnail_key: row.thumbnail_key,
            video_key: row.video_key,
            position: row.position,
            chapter_id: ChapterId::new(row.chapter_id),
            chapter_title: LocalizedText {
                en: row.chapter_en,
                vi: row.chapter_vi,
            },
            course: course.try_into()?,
        }))
    }
}
