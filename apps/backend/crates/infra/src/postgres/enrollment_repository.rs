//! Enrollments.

use std::collections::HashMap;

use async_trait::async_trait;
use backend_domain::{
    enrollments::{
        checkout::{Activation, PaidCheckout},
        enrollment::{EnrolledCourse, Enrollment, EnrollmentStatus},
        money::{cents_to_stored_amount, stored_amount_to_cents},
        ports::EnrollmentRepository,
    },
    error::AppError,
    ids::{CourseId, EnrollmentId, UserId},
};
use sqlx::PgPool;

use super::{course_reader::find_courses, rows::database_error};

/// Works on the table `Enrollment`. The column `amount` keeps its old meaning, which depends on the
/// status, for as long as the old API may come back; `amountMinor` is written, but not read yet.
#[derive(Clone, Debug)]
pub struct PgEnrollmentRepository {
    pool: PgPool,
}

struct EnrollmentRow {
    id: String,
    user_id: String,
    course_id: String,
    amount: i32,
    status: String,
}

impl TryFrom<EnrollmentRow> for Enrollment {
    type Error = AppError;

    fn try_from(row: EnrollmentRow) -> Result<Self, AppError> {
        let status = EnrollmentStatus::parse(&row.status)
            .ok_or_else(|| AppError::internal(format!("unknown status {}", row.status)))?;
        Ok(Self {
            id: EnrollmentId::new(row.id),
            user_id: UserId::new(row.user_id),
            course_id: CourseId::new(row.course_id),
            amount_minor: stored_amount_to_cents(row.amount, status),
            status,
        })
    }
}

/// The values of `amount` and `amountMinor`.
fn columns(cents: i64, status: EnrollmentStatus) -> Result<(i32, i32), AppError> {
    let column = |value: i64| i32::try_from(value).map_err(AppError::internal);
    Ok((
        column(cents_to_stored_amount(cents, status))?,
        column(cents)?,
    ))
}

impl PgEnrollmentRepository {
    /// Works on `pool`.
    #[must_use]
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl EnrollmentRepository for PgEnrollmentRepository {
    async fn find(&self, user: &UserId, course: &CourseId) -> Result<Option<Enrollment>, AppError> {
        let row = sqlx::query_as!(
            EnrollmentRow,
            r#"SELECT id, "userId" AS user_id, "courseId" AS course_id, amount,
                      status::text AS "status!"
               FROM "Enrollment" WHERE "userId" = $1 AND "courseId" = $2"#,
            user.as_str(),
            course.as_str()
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(database_error)?;
        row.map(Enrollment::try_from).transpose()
    }

    /// Keeps `checkoutId`, and gives a cancelled enrollment a new id, so that no old payment can open a
    /// course that was taken away.
    async fn start_pending(
        &self,
        user: &UserId,
        course: &CourseId,
        amount_minor: i64,
    ) -> Result<Enrollment, AppError> {
        let (amount, minor) = columns(amount_minor, EnrollmentStatus::Pending)?;
        sqlx::query!(
            r#"INSERT INTO "Enrollment" AS e (id, "userId", "courseId", amount, "amountMinor")
               VALUES (gen_random_uuid()::text, $1, $2, $3, $4)
               ON CONFLICT ("userId", "courseId") DO UPDATE
               SET amount = $3, "amountMinor" = $4, status = 'Pending',
                   id = CASE WHEN e.status = 'Cancelled' THEN excluded.id ELSE e.id END
               WHERE e.status <> 'Active'"#,
            user.as_str(),
            course.as_str(),
            amount,
            minor
        )
        .execute(&self.pool)
        .await
        .map_err(database_error)?;
        let enrollment = self.find(user, course).await?;
        enrollment.ok_or_else(|| AppError::internal("the new enrollment is gone"))
    }

    async fn activate(&self, checkout: &PaidCheckout) -> Result<Activation, AppError> {
        let mut transaction = self.pool.begin().await.map_err(database_error)?;
        // The lock makes a second report of the same payment wait for the first.
        let row = sqlx::query!(
            r#"SELECT status::text AS "status!", "checkoutId" AS checkout_id, amount FROM "Enrollment"
               WHERE id = $1 AND "userId" = $2 AND "courseId" = $3 FOR UPDATE"#,
            checkout.enrollment_id.as_str(),
            checkout.user_id.as_str(),
            checkout.course_id.as_str()
        )
        .fetch_optional(&mut *transaction)
        .await
        .map_err(database_error)?;
        let Some(row) = row else {
            return Ok(Activation::Missing);
        };
        let is_used = row.checkout_id.as_ref() == Some(&checkout.id);
        match EnrollmentStatus::parse(&row.status) {
            // Rows of the old API do not say which checkout paid for them. Nobody paid for free ones.
            Some(EnrollmentStatus::Active)
                if is_used || (row.checkout_id.is_none() && row.amount > 0) =>
            {
                return Ok(Activation::AlreadyActive);
            }
            Some(EnrollmentStatus::Active) => return Ok(Activation::PaidTwice),
            Some(EnrollmentStatus::Pending) if is_used => return Ok(Activation::AlreadyActive),
            Some(EnrollmentStatus::Pending) => {}
            Some(EnrollmentStatus::Cancelled) | None => return Ok(Activation::Missing),
        }
        let (amount, minor) = columns(checkout.amount_minor, EnrollmentStatus::Active)?;
        sqlx::query!(
            r#"UPDATE "Enrollment"
               SET status = 'Active', amount = $2, "amountMinor" = $3, "checkoutId" = $4
               WHERE id = $1"#,
            checkout.enrollment_id.as_str(),
            amount,
            minor,
            checkout.id
        )
        .execute(&mut *transaction)
        .await
        .map_err(database_error)?;
        transaction.commit().await.map_err(database_error)?;
        Ok(Activation::Activated)
    }

    async fn activate_free(&self, user: &UserId, course: &CourseId) -> Result<(), AppError> {
        sqlx::query!(
            r#"INSERT INTO "Enrollment" AS e
                   (id, "userId", "courseId", amount, "amountMinor", status)
               VALUES (gen_random_uuid()::text, $1, $2, 0, 0, 'Active')
               ON CONFLICT ("userId", "courseId") DO UPDATE
               SET amount = 0, "amountMinor" = 0, status = 'Active'
               WHERE e.status <> 'Active'"#,
            user.as_str(),
            course.as_str()
        )
        .execute(&self.pool)
        .await
        .map(drop)
        .map_err(database_error)
    }

    async fn list_active_courses(&self, user: &UserId) -> Result<Vec<EnrolledCourse>, AppError> {
        let rows = sqlx::query!(
            r#"SELECT e."courseId" AS course_id, count(l.id) AS "total!",
                      count(p.id) AS "completed!"
               FROM "Enrollment" e
               LEFT JOIN "Chapter" c ON c."courseId" = e."courseId"
               LEFT JOIN "Lesson" l ON l."chapterId" = c.id
               LEFT JOIN "LessonProgess" p
                   ON p."lessonId" = l.id AND p."userId" = e."userId" AND p.completed
               WHERE e."userId" = $1 AND e.status = 'Active'
               GROUP BY e.id ORDER BY e."createdAt" DESC, e.id"#,
            user.as_str()
        )
        .fetch_all(&self.pool)
        .await
        .map_err(database_error)?;
        let ids: Vec<String> = rows.iter().map(|row| row.course_id.clone()).collect();
        let courses = find_courses(&self.pool, &ids).await?;
        let mut by_id: HashMap<String, _> = courses
            .into_iter()
            .map(|course| (course.id.to_string(), course))
            .collect();
        let enrolled = rows.into_iter().filter_map(|row| {
            Some(EnrolledCourse {
                course: by_id.remove(&row.course_id)?,
                total_lessons: row.total,
                completed_lessons: row.completed,
            })
        });
        Ok(enrolled.collect())
    }

    async fn stored_price_id(&self, course: &CourseId) -> Result<Option<String>, AppError> {
        sqlx::query_scalar!(
            r#"SELECT "stripePriceId" FROM "Course" WHERE id = $1"#,
            course.as_str()
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(database_error)
    }
}
