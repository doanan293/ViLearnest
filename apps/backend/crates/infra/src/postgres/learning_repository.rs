//! Who has which course, and which lessons they have finished.

use std::collections::HashSet;

use async_trait::async_trait;
use backend_domain::{
    error::AppError,
    ids::{CourseId, LessonId, UserId},
    learning::ports::{EnrollmentReader, ProgressRepository},
};
use sqlx::PgPool;

use super::rows::database_error;

/// Works on the table `LessonProgess`, whose name has a spelling mistake, and reads `Enrollment`.
#[derive(Clone, Debug)]
pub struct PgLearningRepository {
    pool: PgPool,
}

impl PgLearningRepository {
    /// Works on `pool`.
    #[must_use]
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl EnrollmentReader for PgLearningRepository {
    async fn is_active(&self, user: &UserId, course: &CourseId) -> Result<bool, AppError> {
        sqlx::query_scalar!(
            r#"SELECT EXISTS (
                   SELECT FROM "Enrollment"
                   WHERE "userId" = $1 AND "courseId" = $2 AND status = 'Active'
               ) AS "is_active!""#,
            user.as_str(),
            course.as_str()
        )
        .fetch_one(&self.pool)
        .await
        .map_err(database_error)
    }
}

#[async_trait]
impl ProgressRepository for PgLearningRepository {
    async fn completed(&self, user: &UserId) -> Result<HashSet<LessonId>, AppError> {
        let ids = sqlx::query_scalar!(
            r#"SELECT "lessonId" FROM "LessonProgess" WHERE "userId" = $1 AND completed"#,
            user.as_str()
        )
        .fetch_all(&self.pool)
        .await
        .map_err(database_error)?;
        Ok(ids.into_iter().map(LessonId::new).collect())
    }

    async fn complete(&self, user: &UserId, lesson: &LessonId) -> Result<(), AppError> {
        sqlx::query!(
            r#"INSERT INTO "LessonProgess" (id, "userId", "lessonId", completed)
               VALUES (gen_random_uuid()::text, $1, $2, true)
               ON CONFLICT ("userId", "lessonId") DO UPDATE SET completed = true"#,
            user.as_str(),
            lesson.as_str()
        )
        .execute(&self.pool)
        .await
        .map(drop)
        .map_err(database_error)
    }
}
