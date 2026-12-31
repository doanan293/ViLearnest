//! Profiles, the use of files and the numbers of the dashboard in a real database.

use backend_domain::{
    actor::{Actor, Role},
    dashboard::{ports::DashboardReader, stats::DashboardStats},
    ids::UserId,
    profiles::{
        ports::ProfileRepository,
        profile::{Profile, ProfileTexts, ProfileUpdate},
    },
    storage::{
        ports::{StorageUsage, UploadLog},
        upload::{MAX_LEARNER_UPLOADS, UPLOADS_COUNTED_FOR, UploadRecord},
    },
};
use backend_infra::postgres::{
    dashboard_reader::PgDashboardReader, profile_repository::PgProfileRepository,
    storage_usage::PgStorageUsage, upload_log::PgUploadLog,
};
use sqlx::PgPool;
use time::{Date, Month, OffsetDateTime};
use tokio::task::JoinSet;

/// `u1` is an admin and older than `u2`.
async fn fill(pool: &PgPool) {
    let sql = r#"
        INSERT INTO "user" (id, name, email, role, "createdAt") VALUES
            ('u1', 'An', 'an@example.com', 'admin', '2026-01-01'),
            ('u2', 'Bo', 'bo@example.com', NULL, '2026-01-02');
        INSERT INTO "Course" (id, "titleEn", "fileKey", price, duration, "stripePriceId", category,
            slug, "userId") VALUES
            ('c1', 'A', 'uploads/course.png', 1, 1, 'p1', 'x', 'a', 'u1'),
            ('c2', 'B', 'b', 1, 1, 'p2', 'x', 'b', 'u1');
        INSERT INTO "Chapter" (id, "titleEn", position, "courseId") VALUES ('h', 'A', 1, 'c1');
        INSERT INTO "Lesson" (id, "titleEn", position, "chapterId", "thumbnailKey", "videoKey")
            VALUES ('l', 'A', 1, 'h', 'uploads/thumb.png', 'uploads/video.mp4');
        INSERT INTO "Enrollment" (id, "amountMinor", "userId", "courseId", status, "createdAt") VALUES
            ('e1', 1, 'u1', 'c1', 'Active', '2026-02-01 00:00'),
            ('e2', 1, 'u1', 'c2', 'Active', '2026-02-01 23:59:59'),
            ('e3', 1, 'u2', 'c1', 'Pending', '2026-02-01'),
            ('e4', 1, 'u2', 'c2', 'Active', '2026-01-31 23:59:59')"#;
    sqlx::raw_sql(sql).execute(pool).await.unwrap();
}

fn full_texts() -> ProfileTexts {
    let text = |value: &str| Some(value.to_owned());
    ProfileTexts {
        gender: text("a"),
        phone_number: text("b"),
        country: text("c"),
        province: text("d"),
        district: text("e"),
        ward: text("f"),
        address_line: text("g"),
        bio: text("h"),
        facebook_url: text("i"),
        linkedin_url: text("j"),
        github_url: text("k"),
        website_url: text("l"),
        occupation: text("m"),
        organization: text("n"),
        education: text("o"),
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_profile_is_read_back_as_it_was_written(pool: PgPool) {
    fill(&pool).await;
    let profiles = PgProfileRepository::new(pool);
    let id = UserId::new("u1");
    let before = profiles.find(&id).await.unwrap().unwrap();
    assert_eq!((before.role, before.profile), (Role::Admin, None));
    let full = Profile {
        date_of_birth: Some(Date::from_calendar_date(2000, Month::February, 29).unwrap()),
        is_phone_verified: true,
        texts: full_texts(),
    };
    for profile in [full, Profile::default()] {
        let update = ProfileUpdate {
            name: "New".to_owned(),
            image: Some("avatars/u1/a.png".to_owned()),
            profile,
        };
        assert!(profiles.update(&id, &update).await.unwrap());
        let after = profiles.find(&id).await.unwrap().unwrap();
        assert_eq!(after.profile, Some(update.profile));
        assert_eq!((after.name, after.image), (update.name, update.image));
    }
    let missing = UserId::new("x");
    let update = ProfileUpdate {
        name: "X".to_owned(),
        image: None,
        profile: Profile::default(),
    };
    assert!(!profiles.update(&missing, &update).await.unwrap());
    assert_eq!(profiles.find(&missing).await.unwrap(), None);
    let ids = profiles
        .list()
        .await
        .unwrap()
        .into_iter()
        .map(|user| user.id.to_string());
    assert_eq!(ids.collect::<Vec<_>>(), ["u2", "u1"]);
}

#[sqlx::test(migrations = "../../migrations")]
async fn files_of_courses_and_lessons_count_as_used(pool: PgPool) {
    fill(&pool).await;
    let usage = PgStorageUsage::new(pool.clone());
    for (key, expected) in [
        ("uploads/course.png", true),
        ("uploads/thumb.png", true),
        ("uploads/video.mp4", true),
        ("uploads/me.png", false),
    ] {
        let is_used = usage.is_used_by_course_or_lesson(key).await.unwrap();
        assert_eq!(is_used, expected, "{key}");
    }
    assert!(!usage.is_picture_of_user("uploads/me.png").await.unwrap());
    sqlx::raw_sql(r#"UPDATE "user" SET image = 'uploads/me.png' WHERE id = 'u2'"#)
        .execute(&pool)
        .await
        .unwrap();
    assert!(usage.is_picture_of_user("uploads/me.png").await.unwrap());
}

#[sqlx::test(migrations = "../../migrations")]
async fn many_uploads_at_once_stay_within_the_limit(pool: PgPool) {
    fill(&pool).await;
    let log = PgUploadLog::new(pool);
    let now = OffsetDateTime::from_unix_timestamp(1_800_000_000).unwrap();
    let upload = |role, number: i64, at| {
        let user_id = UserId::new("u2");
        UploadRecord::new(&Actor { user_id, role }, &format!("{number}"), at)
    };
    let mut requests = JoinSet::new();
    for number in 0..MAX_LEARNER_UPLOADS + 5 {
        let (log, upload) = (log.clone(), upload(Role::User, number, now));
        requests.spawn(async move { log.record(&upload).await.unwrap() });
    }
    let allowed = requests.join_all().await.into_iter().filter(|&ok| ok);
    assert_eq!(i64::try_from(allowed.count()).unwrap(), MAX_LEARNER_UPLOADS);
    assert!(log.record(&upload(Role::Admin, 100, now)).await.unwrap());
    let tomorrow = now + UPLOADS_COUNTED_FOR;
    assert!(
        log.record(&upload(Role::User, 101, tomorrow))
            .await
            .unwrap()
    );

    assert_eq!(log.oldest_before(now, 5).await.unwrap(), [""; 0]);
    assert_eq!(log.oldest_before(tomorrow, 5).await.unwrap().len(), 5);
    for key in log.oldest_before(tomorrow, 100).await.unwrap() {
        log.forget(&key).await.unwrap();
    }
    let later = tomorrow + UPLOADS_COUNTED_FOR;
    assert_eq!(log.oldest_before(later, 5).await.unwrap(), ["101"]);
}

#[sqlx::test(migrations = "../../migrations")]
async fn only_active_enrollments_are_counted(pool: PgPool) {
    fill(&pool).await;
    let dashboard = PgDashboardReader::new(pool);
    let expected = DashboardStats {
        signups: 2,
        customers: 2,
        courses: 2,
        lessons: 1,
    };
    assert_eq!(dashboard.totals().await.unwrap(), expected);
    let first = Date::from_calendar_date(2026, Month::February, 1).unwrap();
    let days = dashboard.enrollments_by_day(first).await.unwrap();
    assert_eq!(days.into_iter().collect::<Vec<_>>(), [(first, 2)]);
}
