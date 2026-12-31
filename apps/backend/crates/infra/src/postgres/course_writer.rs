//! Changes courses, chapters and lessons. An empty text is stored as `NULL`.

use async_trait::async_trait;
use backend_domain::{
    courses::{
        course::{CourseDraft, LessonChanges, NewCourse},
        errors::{course_has_enrollments, slug_taken},
        ordering::{OrderItem, validate_order},
        ports::CourseWriter,
    },
    enrollments::checkout::LONGEST_PAYMENT_DAYS,
    error::AppError,
    ids::{ChapterId, CourseId, LessonId},
    locale::LocalizedText,
};
use sqlx::{PgConnection, PgPool, postgres::PgQueryResult};

use super::rows::database_error;

/// Writes the tables `Course`, `Chapter` and `Lesson`.
#[derive(Clone, Debug)]
pub struct PgCourseWriter {
    pool: PgPool,
}

impl PgCourseWriter {
    /// Works on `pool`.
    #[must_use]
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

/// Fails when somebody has the course, or may still be paying for it.
pub(super) async fn refuse_enrolled(
    connection: &mut PgConnection,
    course: &str,
) -> Result<(), AppError> {
    let is_taken = sqlx::query_scalar!(
        r#"SELECT EXISTS (
               SELECT FROM "Enrollment"
               WHERE "courseId" = $1
                 AND (status <> 'Pending' OR "updatedAt" > now() - make_interval(days => $2))
           ) AS "is_taken!""#,
        course,
        LONGEST_PAYMENT_DAYS
    )
    .fetch_one(connection)
    .await
    .map_err(database_error)?;
    if is_taken {
        return Err(course_has_enrollments());
    }
    Ok(())
}

fn was_found(result: Result<PgQueryResult, sqlx::Error>) -> Result<bool, AppError> {
    let result = result.map_err(database_error)?;
    Ok(result.rows_affected() > 0)
}

fn slug_or_database_error(error: sqlx::Error) -> AppError {
    let constraint = error
        .as_database_error()
        .and_then(|error| error.constraint());
    if constraint == Some("Course_slug_key") {
        slug_taken()
    } else {
        database_error(error)
    }
}

fn unzip(items: &[OrderItem]) -> (Vec<String>, Vec<i32>) {
    items
        .iter()
        .map(|item| (item.id.clone(), item.position))
        .unzip()
}

/// Writes that also take part in the transaction of somebody else.
#[async_trait]
pub(super) trait CourseRows {
    /// Adds the course itself, without chapters.
    async fn insert_course(&mut self, course: &NewCourse) -> Result<(), AppError>;
}

#[async_trait]
impl CourseRows for PgConnection {
    async fn insert_course(&mut self, course: &NewCourse) -> Result<(), AppError> {
        let CourseDraft {
            details,
            description,
        } = &course.draft;
        sqlx::query!(
            r#"INSERT INTO "Course" (id, "userId", "stripePriceId", "titleEn", "titleVi",
                   "smallDescriptionEn", "smallDescriptionVi", "descriptionEn", "descriptionVi",
                   "fileKey", price, duration, level, category, slug, status)
               VALUES ($1, $2, $3, NULLIF($4, ''), NULLIF($5, ''), NULLIF($6, ''), NULLIF($7, ''),
                   NULLIF($8, ''), NULLIF($9, ''), $10, $11, $12, $13::text::"CourseLevel", $14,
                   $15, $16::text::"CourseStatus")"#,
            course.id.as_str(),
            course.author.as_str(),
            course.placeholder_price_id(),
            details.title.en,
            details.title.vi,
            details.small_description.en,
            details.small_description.vi,
            description.en,
            description.vi,
            details.file_key,
            details.price,
            details.duration,
            details.level.as_str(),
            details.category,
            details.slug,
            details.status.as_str(),
        )
        .execute(self)
        .await
        .map(drop)
        .map_err(slug_or_database_error)
    }
}

#[async_trait]
impl CourseWriter for PgCourseWriter {
    async fn create(&self, course: &NewCourse) -> Result<(), AppError> {
        let mut connection = self.pool.acquire().await.map_err(database_error)?;
        connection.insert_course(course).await
    }

    async fn update(&self, id: &CourseId, draft: &CourseDraft) -> Result<bool, AppError> {
        let CourseDraft {
            details,
            description,
        } = draft;
        let result = sqlx::query!(
            r#"UPDATE "Course" SET "titleEn" = NULLIF($2, ''), "titleVi" = NULLIF($3, ''),
                   "smallDescriptionEn" = NULLIF($4, ''), "smallDescriptionVi" = NULLIF($5, ''),
                   "descriptionEn" = NULLIF($6, ''), "descriptionVi" = NULLIF($7, ''),
                   "fileKey" = $8, price = $9, duration = $10,
                   level = $11::text::"CourseLevel", category = $12, slug = $13,
                   status = $14::text::"CourseStatus"
               WHERE id = $1"#,
            id.as_str(),
            details.title.en,
            details.title.vi,
            details.small_description.en,
            details.small_description.vi,
            description.en,
            description.vi,
            details.file_key,
            details.price,
            details.duration,
            details.level.as_str(),
            details.category,
            details.slug,
            details.status.as_str(),
        )
        .execute(&self.pool)
        .await
        .map_err(slug_or_database_error)?;
        Ok(result.rows_affected() > 0)
    }

    async fn delete(&self, id: &CourseId) -> Result<Option<Vec<String>>, AppError> {
        let mut transaction = self.pool.begin().await.map_err(database_error)?;
        // The lock keeps everybody from enrolling until the course is gone.
        sqlx::query!(
            r#"SELECT id FROM "Course" WHERE id = $1 FOR UPDATE"#,
            id.as_str()
        )
        .fetch_optional(&mut *transaction)
        .await
        .map_err(database_error)?;
        refuse_enrolled(&mut transaction, id.as_str()).await?;
        let files = sqlx::query_scalar!(
            r#"SELECT "fileKey" AS "key!" FROM "Course" WHERE id = $1
               UNION ALL
               SELECT f.key FROM "Lesson" l JOIN "Chapter" c ON c.id = l."chapterId"
               CROSS JOIN LATERAL (VALUES (l."thumbnailKey"), (l."videoKey")) AS f (key)
               WHERE c."courseId" = $1 AND f.key IS NOT NULL"#,
            id.as_str()
        )
        .fetch_all(&mut *transaction)
        .await
        .map_err(database_error)?;
        let query = sqlx::query!(r#"DELETE FROM "Course" WHERE id = $1"#, id.as_str());
        let found = was_found(query.execute(&mut *transaction).await)?;
        transaction.commit().await.map_err(database_error)?;
        Ok(found.then_some(files))
    }

    async fn add_chapter(
        &self,
        course: &CourseId,
        id: &ChapterId,
        title: &LocalizedText,
    ) -> Result<Option<i32>, AppError> {
        let mut transaction = self.pool.begin().await.map_err(database_error)?;
        sqlx::query!(
            r#"SELECT id FROM "Course" WHERE id = $1 FOR NO KEY UPDATE"#,
            course.as_str()
        )
        .fetch_optional(&mut *transaction)
        .await
        .map_err(database_error)?;
        let position = sqlx::query_scalar!(
            r#"INSERT INTO "Chapter" (id, "titleEn", "titleVi", "courseId", position)
               SELECT $1, NULLIF($2, ''), NULLIF($3, ''), id,
                   (SELECT COALESCE(MAX(position), 0) + 1 FROM "Chapter" WHERE "courseId" = $4)
               FROM "Course" WHERE id = $4 RETURNING position"#,
            id.as_str(),
            title.en,
            title.vi,
            course.as_str()
        )
        .fetch_optional(&mut *transaction)
        .await
        .map_err(database_error)?;
        transaction.commit().await.map_err(database_error)?;
        Ok(position)
    }

    async fn delete_chapter(&self, id: &ChapterId) -> Result<Option<Vec<String>>, AppError> {
        let mut transaction = self.pool.begin().await.map_err(database_error)?;
        let files = sqlx::query_scalar!(
            r#"SELECT f.key AS "key!" FROM "Lesson" l
               CROSS JOIN LATERAL (VALUES (l."thumbnailKey"), (l."videoKey")) AS f (key)
               WHERE l."chapterId" = $1 AND f.key IS NOT NULL"#,
            id.as_str()
        )
        .fetch_all(&mut *transaction)
        .await
        .map_err(database_error)?;
        let query = sqlx::query!(r#"DELETE FROM "Chapter" WHERE id = $1"#, id.as_str());
        let found = was_found(query.execute(&mut *transaction).await)?;
        transaction.commit().await.map_err(database_error)?;
        Ok(found.then_some(files))
    }

    async fn reorder_chapters(
        &self,
        course: &CourseId,
        items: &[OrderItem],
    ) -> Result<bool, AppError> {
        let mut transaction = self.pool.begin().await.map_err(database_error)?;
        let parent = sqlx::query!(
            r#"SELECT id FROM "Course" WHERE id = $1 FOR NO KEY UPDATE"#,
            course.as_str()
        )
        .fetch_optional(&mut *transaction)
        .await
        .map_err(database_error)?;
        if parent.is_none() {
            return Ok(false);
        }
        let siblings = sqlx::query_as!(
            OrderItem,
            r#"SELECT id, position FROM "Chapter" WHERE "courseId" = $1 ORDER BY id FOR UPDATE"#,
            course.as_str()
        )
        .fetch_all(&mut *transaction)
        .await
        .map_err(database_error)?;
        validate_order(items, &siblings)?;
        let (ids, positions) = unzip(items);
        sqlx::query!(
            r#"UPDATE "Chapter" c SET position = o.position
               FROM unnest($1::text[], $2::int4[]) AS o (id, position) WHERE c.id = o.id"#,
            &ids,
            &positions
        )
        .execute(&mut *transaction)
        .await
        .map_err(database_error)?;
        transaction.commit().await.map_err(database_error)?;
        Ok(true)
    }

    async fn add_lesson(
        &self,
        chapter: &ChapterId,
        id: &LessonId,
        title: &LocalizedText,
    ) -> Result<Option<i32>, AppError> {
        let mut transaction = self.pool.begin().await.map_err(database_error)?;
        sqlx::query!(
            r#"SELECT id FROM "Chapter" WHERE id = $1 FOR NO KEY UPDATE"#,
            chapter.as_str()
        )
        .fetch_optional(&mut *transaction)
        .await
        .map_err(database_error)?;
        let position = sqlx::query_scalar!(
            r#"INSERT INTO "Lesson" (id, "titleEn", "titleVi", "chapterId", position)
               SELECT $1, NULLIF($2, ''), NULLIF($3, ''), id,
                   (SELECT COALESCE(MAX(position), 0) + 1 FROM "Lesson" WHERE "chapterId" = $4)
               FROM "Chapter" WHERE id = $4 RETURNING position"#,
            id.as_str(),
            title.en,
            title.vi,
            chapter.as_str()
        )
        .fetch_optional(&mut *transaction)
        .await
        .map_err(database_error)?;
        transaction.commit().await.map_err(database_error)?;
        Ok(position)
    }

    async fn update_lesson(
        &self,
        id: &LessonId,
        changes: &LessonChanges,
    ) -> Result<bool, AppError> {
        let query = sqlx::query!(
            r#"UPDATE "Lesson" SET
                   "titleEn" = NULLIF(COALESCE($2, "titleEn"), ''),
                   "titleVi" = NULLIF(COALESCE($3, "titleVi"), ''),
                   "descriptionEn" = NULLIF(COALESCE($4, "descriptionEn"), ''),
                   "descriptionVi" = NULLIF(COALESCE($5, "descriptionVi"), ''),
                   "thumbnailKey" = NULLIF(COALESCE($6, "thumbnailKey"), ''),
                   "videoKey" = NULLIF(COALESCE($7, "videoKey"), '')
               WHERE id = $1"#,
            id.as_str(),
            changes.title.en,
            changes.title.vi,
            changes.description.en,
            changes.description.vi,
            changes.thumbnail_key,
            changes.video_key
        );
        was_found(query.execute(&self.pool).await)
    }

    async fn delete_lesson(&self, id: &LessonId) -> Result<Option<Vec<String>>, AppError> {
        let deleted = sqlx::query!(
            r#"DELETE FROM "Lesson" WHERE id = $1 RETURNING "thumbnailKey", "videoKey""#,
            id.as_str()
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(database_error)?;
        Ok(deleted.map(|row| {
            let files = [row.thumbnailKey, row.videoKey];
            files.into_iter().flatten().collect()
        }))
    }

    async fn reorder_lessons(
        &self,
        chapter: &ChapterId,
        items: &[OrderItem],
    ) -> Result<bool, AppError> {
        let mut transaction = self.pool.begin().await.map_err(database_error)?;
        let parent = sqlx::query!(
            r#"SELECT id FROM "Chapter" WHERE id = $1 FOR NO KEY UPDATE"#,
            chapter.as_str()
        )
        .fetch_optional(&mut *transaction)
        .await
        .map_err(database_error)?;
        if parent.is_none() {
            return Ok(false);
        }
        let siblings = sqlx::query_as!(
            OrderItem,
            r#"SELECT id, position FROM "Lesson" WHERE "chapterId" = $1 ORDER BY id FOR UPDATE"#,
            chapter.as_str()
        )
        .fetch_all(&mut *transaction)
        .await
        .map_err(database_error)?;
        validate_order(items, &siblings)?;
        let (ids, positions) = unzip(items);
        sqlx::query!(
            r#"UPDATE "Lesson" l SET position = o.position
               FROM unnest($1::text[], $2::int4[]) AS o (id, position) WHERE l.id = o.id"#,
            &ids,
            &positions
        )
        .execute(&mut *transaction)
        .await
        .map_err(database_error)?;
        transaction.commit().await.map_err(database_error)?;
        Ok(true)
    }
}
