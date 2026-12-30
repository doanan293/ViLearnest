//! Writes whole courses.

use async_trait::async_trait;
use backend_domain::{
    courses::course::NewCourse,
    error::AppError,
    ids::{CourseId, UserId},
    imports::{
        course::{ImportPlan, ImportedChapter, ImportedLesson},
        ports::CourseImporter,
    },
};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use super::{course_writer::CourseRows, rows::database_error};

/// Works on the tables `Course`, `Chapter` and `Lesson`.
#[derive(Clone, Debug)]
pub struct PgCourseImporter {
    pool: PgPool,
}

impl PgCourseImporter {
    /// Works on `pool`.
    #[must_use]
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

/// Locks the course, so that nobody can enroll until the transaction ends, and returns its id.
async fn lock_replaceable(
    connection: &mut PgConnection,
    slug: &str,
) -> Result<Option<String>, AppError> {
    let id = sqlx::query_scalar!(
        r#"SELECT id FROM "Course" WHERE slug = $1 FOR UPDATE"#,
        slug
    )
    .fetch_optional(&mut *connection)
    .await
    .map_err(database_error)?;
    let Some(id) = id else {
        return Ok(None);
    };
    let is_taken = sqlx::query_scalar!(
        r#"SELECT EXISTS (SELECT FROM "Enrollment" WHERE "courseId" = $1) AS "is_taken!""#,
        id
    )
    .fetch_one(connection)
    .await
    .map_err(database_error)?;
    if is_taken {
        let detail = format!("{slug} has enrollments, which would be lost");
        return Err(AppError::conflict("COURSE_HAS_ENROLLMENTS", detail));
    }
    Ok(Some(id))
}

async fn insert_chapter(
    connection: &mut PgConnection,
    course: &str,
    chapter: &ImportedChapter,
    position: i32,
) -> Result<String, AppError> {
    sqlx::query_scalar!(
        r#"INSERT INTO "Chapter" (id, "courseId", "titleEn", "titleVi", position)
           VALUES (gen_random_uuid()::text, $1, $2, $3, $4) RETURNING id"#,
        course,
        chapter.title.en,
        chapter.title.vi,
        position
    )
    .fetch_one(connection)
    .await
    .map_err(database_error)
}

async fn insert_lesson(
    connection: &mut PgConnection,
    chapter: &str,
    lesson: &ImportedLesson,
    position: i32,
) -> Result<(), AppError> {
    sqlx::query!(
        r#"INSERT INTO "Lesson" (id, "chapterId", "titleEn", "titleVi", "descriptionEn",
               "descriptionVi", "thumbnailKey", "videoKey", position)
           VALUES (gen_random_uuid()::text, $1, $2, $3, $4, $5, $6, $7, $8)"#,
        chapter,
        lesson.title.en,
        lesson.title.vi,
        lesson.description.en,
        lesson.description.vi,
        lesson.thumbnail_key,
        lesson.video_key,
        position
    )
    .execute(connection)
    .await
    .map(drop)
    .map_err(database_error)
}

#[async_trait]
impl CourseImporter for PgCourseImporter {
    async fn find_author(&self, email: &str) -> Result<Option<UserId>, AppError> {
        let id = sqlx::query_scalar!(
            r#"SELECT id FROM "user" WHERE lower(email) = lower($1)"#,
            email
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(database_error)?;
        Ok(id.map(UserId::new))
    }

    async fn check_replaceable(&self, slug: &str) -> Result<(), AppError> {
        let mut transaction = self.pool.begin().await.map_err(database_error)?;
        lock_replaceable(&mut transaction, slug).await.map(drop)
    }

    async fn replace(&self, author: &UserId, plan: &ImportPlan) -> Result<(), AppError> {
        let course = NewCourse {
            id: CourseId::new(Uuid::new_v4().to_string()),
            author: author.clone(),
            draft: plan.draft.clone(),
        };
        let mut transaction = self.pool.begin().await.map_err(database_error)?;
        if let Some(old) = lock_replaceable(&mut transaction, &course.draft.details.slug).await? {
            sqlx::query!(r#"DELETE FROM "Course" WHERE id = $1"#, old)
                .execute(&mut *transaction)
                .await
                .map_err(database_error)?;
        }
        transaction.insert_course(&course).await?;
        for (chapter, position) in plan.chapters.iter().zip(1..) {
            let id =
                insert_chapter(&mut transaction, course.id.as_str(), chapter, position).await?;
            for (lesson, position) in chapter.lessons.iter().zip(1..) {
                insert_lesson(&mut transaction, &id, lesson, position).await?;
            }
        }
        transaction.commit().await.map_err(database_error)
    }
}
