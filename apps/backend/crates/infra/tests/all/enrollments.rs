//! Enrollments in a real database. Every test gets its own.

use backend_domain::{
    dashboard::ports::DashboardReader,
    enrollments::{
        checkout::{Activation, PaidCheckout},
        enrollment::EnrollmentStatus,
        ports::{CustomerRepository, EnrollmentRepository},
    },
    ids::{CourseId, EnrollmentId, UserId},
};
use backend_infra::postgres::{
    customer_repository::PgCustomerRepository, dashboard_reader::PgDashboardReader,
    enrollment_repository::PgEnrollmentRepository,
};
use sqlx::PgPool;
use time::Date;

/// Learners `an` and `bo`, and courses `rust` and `go` with two lessons each.
const ROWS: &str = r#"
    INSERT INTO "user" (id, name, email) VALUES ('an', 'An', 'an@b.co'), ('bo', 'Bo', 'bo@b.co');
    INSERT INTO "Course" (id, "titleEn", "fileKey", price, duration, level, category, slug,
                          status, "stripePriceId", "userId")
    SELECT id, id, 'a.png', 99, 1, 'Beginner', 'Dev', id, 'Archived', 'price_' || id, 'bo'
    FROM (VALUES ('rust'), ('go')) AS c (id);
    INSERT INTO "Chapter" (id, "titleEn", position, "courseId")
    VALUES ('rust-c', 'C', 1, 'rust'), ('go-c', 'C', 1, 'go');
    INSERT INTO "Lesson" (id, "titleEn", position, "chapterId")
    SELECT c || n, 'L', n, c FROM (VALUES ('rust-c'), ('go-c')) AS c (c), generate_series(1, 2) n;
"#;

struct Desk {
    pool: PgPool,
    repository: PgEnrollmentRepository,
    an: UserId,
    rust: CourseId,
}

impl Desk {
    async fn new(pool: PgPool) -> Self {
        let desk = Self {
            repository: PgEnrollmentRepository::new(pool.clone()),
            pool,
            an: UserId::new("an"),
            rust: CourseId::new("rust"),
        };
        desk.execute(ROWS).await;
        desk
    }

    async fn execute(&self, sql: &'static str) {
        sqlx::raw_sql(sql).execute(&self.pool).await.unwrap();
    }

    /// Starts to buy `rust` and returns the paid checkout `id` for it.
    async fn paid(&self, id: &str) -> PaidCheckout {
        let started = self
            .repository
            .start_pending(&self.an, &self.rust, 9900)
            .await
            .unwrap();
        PaidCheckout {
            id: id.to_owned(),
            amount_minor: 4900,
            customer_id: "cus_1".to_owned(),
            user_id: self.an.clone(),
            course_id: self.rust.clone(),
            enrollment_id: started.id,
        }
    }

    async fn activate(&self, checkout: &PaidCheckout) -> Activation {
        self.repository.activate(checkout).await.unwrap()
    }

    /// Status, `amountMinor` and `checkoutId`.
    async fn row(&self) -> (String, i32, Option<String>) {
        let sql = r#"SELECT status::text, "amountMinor", "checkoutId" FROM "Enrollment""#;
        sqlx::query_as(sql).fetch_one(&self.pool).await.unwrap()
    }
}

fn row(status: &str, minor: i32, checkout: Option<&str>) -> (String, i32, Option<String>) {
    let checkout = checkout.map(str::to_owned);
    (status.to_owned(), minor, checkout)
}

#[sqlx::test(migrations = "../../migrations")]
async fn the_price_is_replaced_by_what_was_paid(pool: PgPool) {
    let desk = Desk::new(pool).await;
    let checkout = desk.paid("cs_1").await;
    assert_eq!(desk.row().await, row("Pending", 9900, None));
    let find = || desk.repository.find(&desk.an, &desk.rust);
    let pending = find().await.unwrap().unwrap();
    assert_eq!(
        (pending.status, pending.amount_minor),
        (EnrollmentStatus::Pending, 9900)
    );
    assert_eq!(desk.activate(&checkout).await, Activation::Activated);
    assert_eq!(desk.row().await, row("Active", 4900, Some("cs_1")));
    assert_eq!(find().await.unwrap().unwrap().amount_minor, 4900);
    // Buying again changes nothing.
    let again = desk
        .repository
        .start_pending(&desk.an, &desk.rust, 100)
        .await
        .unwrap();
    assert_eq!(
        (again.status, again.amount_minor),
        (EnrollmentStatus::Active, 4900)
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_payment_that_is_reported_twice_at_once_counts_once(pool: PgPool) {
    let desk = Desk::new(pool).await;
    let checkout = desk.paid("cs_1").await;
    let (first, second) = tokio::join!(desk.activate(&checkout), desk.activate(&checkout));
    let expected = [Activation::Activated, Activation::AlreadyActive];
    assert!([first, second] == expected || [second, first] == expected);
    let other = PaidCheckout {
        id: "cs_2".to_owned(),
        ..checkout
    };
    assert_eq!(desk.activate(&other).await, Activation::PaidTwice);
    assert_eq!(desk.row().await, row("Active", 4900, Some("cs_1")));
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_checkout_must_fit_the_enrollment(pool: PgPool) {
    let desk = Desk::new(pool).await;
    let checkout = desk.paid("cs_1").await;
    for wrong in [
        PaidCheckout {
            user_id: UserId::new("bo"),
            ..checkout.clone()
        },
        PaidCheckout {
            course_id: CourseId::new("go"),
            ..checkout.clone()
        },
        PaidCheckout {
            enrollment_id: EnrollmentId::new("x"),
            ..checkout
        },
    ] {
        assert_eq!(desk.activate(&wrong).await, Activation::Missing);
    }
    assert_eq!(desk.row().await, row("Pending", 9900, None));
}

#[sqlx::test(migrations = "../../migrations")]
async fn an_old_payment_does_not_bring_back_a_cancelled_course(pool: PgPool) {
    let desk = Desk::new(pool).await;
    let checkout = desk.paid("cs_1").await;
    desk.activate(&checkout).await;
    desk.execute(r#"UPDATE "Enrollment" SET status = 'Cancelled'"#)
        .await;
    assert_eq!(desk.activate(&checkout).await, Activation::TakenAway);
    let second = desk.paid("cs_2").await;
    assert_eq!(desk.activate(&checkout).await, Activation::Missing);
    assert_eq!(desk.row().await.0, "Pending");
    assert_eq!(desk.activate(&second).await, Activation::Activated);
}

#[sqlx::test(migrations = "../../migrations")]
async fn paying_for_a_course_that_became_free_is_reported(pool: PgPool) {
    let desk = Desk::new(pool).await;
    let checkout = desk.paid("cs_1").await;
    desk.repository
        .activate_free(&desk.an, &desk.rust)
        .await
        .unwrap();
    assert_eq!(desk.activate(&checkout).await, Activation::PaidTwice);
    assert_eq!(desk.row().await, row("Active", 0, None));
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_free_course_is_active_at_once(pool: PgPool) {
    let desk = Desk::new(pool).await;
    desk.paid("cs_1").await;
    for _ in 0..2 {
        desk.repository
            .activate_free(&desk.an, &desk.rust)
            .await
            .unwrap();
        assert_eq!(desk.row().await, row("Active", 0, None));
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn the_chart_shows_the_day_of_the_payment(pool: PgPool) {
    let desk = Desk::new(pool.clone()).await;
    let checkout = desk.paid("cs_1").await;
    desk.execute(r#"UPDATE "Enrollment" SET "createdAt" = '2020-01-01'"#)
        .await;
    desk.activate(&checkout).await;
    let today: Date = sqlx::query_scalar("SELECT now()::date")
        .fetch_one(&pool)
        .await
        .unwrap();
    let days = PgDashboardReader::new(pool)
        .enrollments_by_day(today)
        .await
        .unwrap();
    assert_eq!(days.into_iter().collect::<Vec<_>>(), [(today, 1)]);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_learner_sees_their_courses_with_progress(pool: PgPool) {
    let desk = Desk::new(pool).await;
    desk.repository
        .activate_free(&desk.an, &desk.rust)
        .await
        .unwrap();
    desk.repository
        .start_pending(&desk.an, &CourseId::new("go"), 100)
        .await
        .unwrap();
    desk.execute(
        r#"INSERT INTO "LessonProgess" (id, "userId", "lessonId", completed) VALUES
           ('1', 'an', 'rust-c1', true), ('2', 'an', 'rust-c2', false),
           ('3', 'an', 'go-c1', true), ('4', 'bo', 'rust-c2', true)"#,
    )
    .await;
    let courses = desk.repository.list_active_courses(&desk.an).await.unwrap();
    assert_eq!(courses.len(), 1);
    assert_eq!(courses[0].course.id, desk.rust);
    assert_eq!(
        (courses[0].total_lessons, courses[0].completed_lessons),
        (2, 1)
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn the_first_customer_id_stays(pool: PgPool) {
    let desk = Desk::new(pool.clone()).await;
    let customers = PgCustomerRepository::new(pool);
    assert_eq!(customers.find(&desk.an).await.unwrap(), None);
    for id in ["cus_1", "cus_2"] {
        assert_eq!(customers.remember(&desk.an, id).await.unwrap(), "cus_1");
    }
    assert_eq!(
        customers.find(&desk.an).await.unwrap().as_deref(),
        Some("cus_1")
    );
    let error = customers
        .remember(&UserId::new("x"), "cus_3")
        .await
        .unwrap_err();
    assert_eq!(error.code, "USER_NOT_FOUND");
}
