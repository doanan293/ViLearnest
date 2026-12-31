//! Courses in a real database. Every test gets its own.

use backend_domain::{
    courses::{
        course::{
            CourseDetails, CourseDraft, CourseLevel, CourseOutline, CourseStatus, LessonChanges,
            NewCourse,
        },
        ordering::OrderItem,
        ports::{CourseReader, CourseWriter, LessonReader},
    },
    ids::{ChapterId, CourseId, LessonId, UserId},
    learning::ports::{EnrollmentReader, ProgressRepository},
    locale::LocalizedText,
};
use backend_infra::postgres::{
    course_reader::PgCourseReader, course_writer::PgCourseWriter,
    learning_repository::PgLearningRepository,
};
use sqlx::PgPool;
use tokio::task::JoinSet;

fn text(en: &str, vi: &str) -> LocalizedText {
    LocalizedText {
        en: Some(en.to_owned()),
        vi: Some(vi.to_owned()),
    }
}

fn title() -> LocalizedText {
    LocalizedText {
        en: Some("Title".to_owned()),
        vi: None,
    }
}

fn draft(slug: &str) -> CourseDraft {
    CourseDraft {
        details: CourseDetails {
            title: title(),
            small_description: LocalizedText::default(),
            file_key: "courses/a.png".to_owned(),
            price: 99,
            duration: 10,
            level: CourseLevel::Advanced,
            category: "Design".to_owned(),
            slug: slug.to_owned(),
            status: CourseStatus::Published,
        },
        description: LocalizedText {
            en: Some("Long".to_owned()),
            vi: None,
        },
    }
}

fn item(id: &str, position: i32) -> OrderItem {
    OrderItem {
        id: id.to_owned(),
        position,
    }
}

/// Two courses, each with two chapters, each with two lessons: `a`, `a1`, `a11`.
struct Shelf {
    pool: PgPool,
    reader: PgCourseReader,
    writer: PgCourseWriter,
    learning: PgLearningRepository,
}

impl Shelf {
    async fn new(pool: PgPool) -> Self {
        let shelf = Self {
            reader: PgCourseReader::new(pool.clone()),
            writer: PgCourseWriter::new(pool.clone()),
            learning: PgLearningRepository::new(pool.clone()),
            pool,
        };
        shelf
            .execute(r#"INSERT INTO "user" (id, name, email) VALUES ('u', 'An', 'an@b.co')"#)
            .await;
        for course in ["a", "b"] {
            shelf.add_course(course).await;
        }
        shelf
    }

    async fn add_course(&self, id: &str) {
        let new = NewCourse {
            id: CourseId::new(id),
            author: UserId::new("u"),
            draft: draft(id),
        };
        self.writer.create(&new).await.unwrap();
        for number in 1..=2 {
            let chapter = ChapterId::new(format!("{id}{number}"));
            let position = self.writer.add_chapter(&new.id, &chapter, &title()).await;
            assert_eq!(position.unwrap(), Some(number));
            for number in 1..=2 {
                let lesson = LessonId::new(format!("{chapter}{number}"));
                let position = self.writer.add_lesson(&chapter, &lesson, &title()).await;
                assert_eq!(position.unwrap(), Some(number));
            }
        }
    }

    async fn execute(&self, sql: &'static str) {
        sqlx::raw_sql(sql).execute(&self.pool).await.unwrap();
    }

    async fn outline(&self, id: &str) -> CourseOutline {
        CourseReader::find(&self.reader, &CourseId::new(id))
            .await
            .unwrap()
            .unwrap()
    }

    async fn chapters(&self, id: &str) -> Vec<String> {
        let outline = self.outline(id).await;
        outline
            .chapters
            .iter()
            .map(|chapter| chapter.id.to_string())
            .collect()
    }

    async fn lessons(&self, id: &str) -> Vec<String> {
        let outline = self.outline(id).await;
        let lessons = outline.chapters.iter().flat_map(|chapter| &chapter.lessons);
        lessons.map(|lesson| lesson.id.to_string()).collect()
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_course_is_read_back_as_it_was_written(pool: PgPool) {
    let shelf = Shelf::new(pool).await;
    let outline = shelf.outline("a").await;
    assert_eq!(outline.course.details, draft("a").details);
    assert_eq!(outline.description, draft("a").description);
    assert_eq!(shelf.chapters("a").await, ["a1", "a2"]);
    assert_eq!(shelf.lessons("a").await, ["a11", "a12", "a21", "a22"]);
    assert_eq!(shelf.reader.find_by_slug("a").await.unwrap(), Some(outline));
    assert_eq!(shelf.reader.find_by_slug("c").await.unwrap(), None);
}

#[sqlx::test(migrations = "../../migrations")]
async fn lists_are_sorted_and_only_published_courses_are_public(pool: PgPool) {
    let shelf = Shelf::new(pool).await;
    shelf.add_course("c").await;
    shelf
        .execute(r#"UPDATE "Course" SET "createdAt" = '2020-01-01' WHERE id = 'c'"#)
        .await;
    shelf
        .execute(r#"UPDATE "Course" SET status = 'Archived' WHERE id = 'b'"#)
        .await;
    let ids = |courses: Vec<backend_domain::courses::course::Course>| {
        courses
            .into_iter()
            .map(|course| course.id.to_string())
            .collect::<Vec<_>>()
    };
    assert_eq!(
        ids(shelf.reader.list_published().await.unwrap()),
        ["a", "c"]
    );
    assert_eq!(ids(shelf.reader.list_all().await.unwrap()), ["b", "a", "c"]);
    assert_eq!(ids(shelf.reader.list_recent(1).await.unwrap()), ["b"]);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_slug_belongs_to_one_course(pool: PgPool) {
    let shelf = Shelf::new(pool).await;
    let id = CourseId::new("b");
    let error = shelf.writer.update(&id, &draft("a")).await.unwrap_err();
    assert_eq!(error.code, "COURSE_SLUG_TAKEN");
    assert!(shelf.writer.update(&id, &draft("moved")).await.unwrap());
    shelf
        .writer
        .update(&CourseId::new("a"), &draft("b"))
        .await
        .unwrap();
    // The old address of a renamed course is free again.
    let new = NewCourse {
        id: CourseId::new("c"),
        author: UserId::new("u"),
        draft: draft("a"),
    };
    shelf.writer.create(&new).await.unwrap();
    assert!(
        !shelf
            .writer
            .update(&CourseId::new("x"), &draft("x"))
            .await
            .unwrap()
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn siblings_swap_places(pool: PgPool) {
    let shelf = Shelf::new(pool).await;
    let (course, chapter) = (CourseId::new("a"), ChapterId::new("a1"));
    let order = [item("a1", 2), item("a2", 1)];
    assert!(
        shelf
            .writer
            .reorder_chapters(&course, &order)
            .await
            .unwrap()
    );
    let order = [item("a11", 2), item("a12", 1)];
    assert!(
        shelf
            .writer
            .reorder_lessons(&chapter, &order)
            .await
            .unwrap()
    );
    assert_eq!(shelf.chapters("a").await, ["a2", "a1"]);
    assert_eq!(shelf.lessons("a").await, ["a21", "a22", "a12", "a11"]);
    assert_eq!(shelf.lessons("b").await, ["b11", "b12", "b21", "b22"]);
    let (course, chapter) = (CourseId::new("x"), ChapterId::new("x"));
    assert!(
        !shelf
            .writer
            .reorder_chapters(&course, &order)
            .await
            .unwrap()
    );
    assert!(
        !shelf
            .writer
            .reorder_lessons(&chapter, &order)
            .await
            .unwrap()
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_refused_order_changes_nothing(pool: PgPool) {
    let shelf = Shelf::new(pool).await;
    let (before, other) = (shelf.outline("a").await, shelf.outline("b").await);
    for order in [
        vec![],
        vec![item("a1", 2)],
        vec![item("a1", 0)],
        vec![item("a1", 3), item("b1", 4)],
    ] {
        let result = shelf
            .writer
            .reorder_chapters(&CourseId::new("a"), &order)
            .await;
        assert_eq!(result.unwrap_err().code, "INVALID_ORDER");
    }
    for order in [vec![item("a11", 2)], vec![item("a11", 3), item("a21", 4)]] {
        let result = shelf
            .writer
            .reorder_lessons(&ChapterId::new("a1"), &order)
            .await;
        assert_eq!(result.unwrap_err().code, "INVALID_ORDER");
    }
    assert_eq!(
        (shelf.outline("a").await, shelf.outline("b").await),
        (before, other)
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_failure_in_the_middle_undoes_the_whole_order(pool: PgPool) {
    let shelf = Shelf::new(pool).await;
    shelf
        .execute(
            r#"CREATE FUNCTION fail() RETURNS trigger LANGUAGE plpgsql AS
               $$ BEGIN RAISE EXCEPTION 'forced'; END $$;
               CREATE TRIGGER fail BEFORE UPDATE ON "Chapter" FOR EACH ROW
               WHEN (NEW.id = 'a2') EXECUTE FUNCTION fail()"#,
        )
        .await;
    let order = [item("a1", 2), item("a2", 1)];
    let error = shelf
        .writer
        .reorder_chapters(&CourseId::new("a"), &order)
        .await
        .unwrap_err();
    assert_eq!(error.code, "INTERNAL_ERROR");
    assert_eq!(shelf.chapters("a").await, ["a1", "a2"]);
}

#[sqlx::test(migrations = "../../migrations")]
async fn chapters_added_at_once_get_different_places(pool: PgPool) {
    let shelf = Shelf::new(pool).await;
    let mut tasks = JoinSet::new();
    for number in 0..8 {
        let writer = shelf.writer.clone();
        tasks.spawn(async move {
            let id = ChapterId::new(format!("new-{number}"));
            writer
                .add_chapter(&CourseId::new("a"), &id, &title())
                .await
                .unwrap()
                .unwrap()
        });
    }
    let mut positions = tasks.join_all().await;
    positions.sort_unstable();
    assert_eq!(positions, (3..=10).collect::<Vec<_>>());
    let nowhere = CourseId::new("x");
    let added = shelf
        .writer
        .add_chapter(&nowhere, &ChapterId::new("y"), &title())
        .await;
    assert_eq!(added.unwrap(), None);
    let nowhere = ChapterId::new("x");
    let added = shelf
        .writer
        .add_lesson(&nowhere, &LessonId::new("y"), &title())
        .await;
    assert_eq!(added.unwrap(), None);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_lesson_keeps_what_a_change_leaves_out(pool: PgPool) {
    let shelf = Shelf::new(pool).await;
    let id = LessonId::new("a11");
    let first = LessonChanges {
        title: text("One", "Một"),
        description: text("Text", "Chữ"),
        thumbnail_key: Some("t".to_owned()),
        video_key: Some("v".to_owned()),
    };
    assert!(shelf.writer.update_lesson(&id, &first).await.unwrap());
    let second = LessonChanges {
        title: LocalizedText {
            en: Some(String::new()),
            vi: None,
        },
        video_key: Some("w".to_owned()),
        ..LessonChanges::default()
    };
    assert!(shelf.writer.update_lesson(&id, &second).await.unwrap());
    let lesson = LessonReader::find(&shelf.reader, &id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(
        lesson.title,
        LocalizedText {
            en: None,
            vi: Some("Một".to_owned())
        }
    );
    assert_eq!(lesson.description, first.description);
    assert_eq!(lesson.thumbnail_key.as_deref(), Some("t"));
    assert_eq!(lesson.video_key.as_deref(), Some("w"));
    assert_eq!(
        (lesson.chapter_id.as_str(), lesson.course.id.as_str()),
        ("a1", "a")
    );
    let missing = LessonId::new("x");
    assert!(!shelf.writer.update_lesson(&missing, &first).await.unwrap());
    assert_eq!(
        LessonReader::find(&shelf.reader, &missing).await.unwrap(),
        None
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn an_abandoned_checkout_does_not_keep_a_course_for_ever(pool: PgPool) {
    let shelf = Shelf::new(pool).await;
    let course = CourseId::new("a");
    for (status, age, is_kept) in [
        ("Pending", 13, true),
        ("Active", 99, true),
        ("Cancelled", 99, true),
        ("Pending", 15, false),
    ] {
        sqlx::query(r#"DELETE FROM "Enrollment""#)
            .execute(&shelf.pool)
            .await
            .unwrap();
        sqlx::query(
            r#"INSERT INTO "Enrollment" (id, "amountMinor", "userId", "courseId", status, "updatedAt")
               VALUES ('e', 1, 'u', 'a', $1::"EnrollmentStatus", now() - make_interval(days => $2))"#,
        )
        .bind(status)
        .bind(age)
        .execute(&shelf.pool)
        .await
        .unwrap();
        let result = shelf.writer.delete(&course).await;
        assert_eq!(result.is_err(), is_kept, "{status} for {age} days");
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn deleting_takes_what_is_inside_and_leaves_the_neighbours(pool: PgPool) {
    let shelf = Shelf::new(pool).await;
    shelf
        .execute(r#"UPDATE "Lesson" SET "videoKey" = id || '.mp4', "thumbnailKey" = NULL"#)
        .await;
    shelf
        .execute(
            r#"INSERT INTO "Enrollment" (id, "amountMinor", "userId", "courseId")
               VALUES ('e', 1, 'u', 'a'), ('f', 1, 'u', 'b')"#,
        )
        .await;
    let user = UserId::new("u");
    for lesson in ["a11", "a12", "a21", "b11"] {
        shelf
            .learning
            .complete(&user, &LessonId::new(lesson))
            .await
            .unwrap();
    }
    let files = shelf
        .writer
        .delete_lesson(&LessonId::new("a11"))
        .await
        .unwrap();
    assert_eq!(files.unwrap(), ["a11.mp4"]);
    assert_eq!(shelf.lessons("a").await, ["a12", "a21", "a22"]);
    let files = shelf
        .writer
        .delete_chapter(&ChapterId::new("a1"))
        .await
        .unwrap();
    assert_eq!(files.unwrap(), ["a12.mp4"]);
    assert_eq!(shelf.lessons("a").await, ["a21", "a22"]);
    assert_eq!(shelf.learning.completed(&user).await.unwrap().len(), 2);
    let refused = shelf.writer.delete(&CourseId::new("a")).await.unwrap_err();
    assert_eq!(refused.code, "COURSE_HAS_ENROLLMENTS");
    assert_eq!(shelf.learning.completed(&user).await.unwrap().len(), 2);
    sqlx::query(r#"DELETE FROM "Enrollment" WHERE "courseId" = 'a'"#)
        .execute(&shelf.pool)
        .await
        .unwrap();
    let files = shelf.writer.delete(&CourseId::new("a")).await.unwrap();
    assert_eq!(files.unwrap(), ["courses/a.png", "a21.mp4", "a22.mp4"]);
    let left = shelf.learning.completed(&user).await.unwrap();
    assert_eq!(left.into_iter().collect::<Vec<_>>(), [LessonId::new("b11")]);
    let enrollments: Vec<String> = sqlx::query_scalar(r#"SELECT id FROM "Enrollment""#)
        .fetch_all(&shelf.pool)
        .await
        .unwrap();
    assert_eq!(enrollments, ["f"]);
    assert_eq!(shelf.chapters("b").await, ["b1", "b2"]);
    assert!(
        shelf
            .writer
            .delete(&CourseId::new("a"))
            .await
            .unwrap()
            .is_none()
    );
    assert!(
        shelf
            .writer
            .delete_chapter(&ChapterId::new("a1"))
            .await
            .unwrap()
            .is_none()
    );
    assert!(
        shelf
            .writer
            .delete_lesson(&LessonId::new("a11"))
            .await
            .unwrap()
            .is_none()
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn only_an_active_enrollment_counts(pool: PgPool) {
    let shelf = Shelf::new(pool).await;
    let is_active = async || {
        let (user, course) = (UserId::new("u"), CourseId::new("a"));
        shelf.learning.is_active(&user, &course).await.unwrap()
    };
    assert!(!is_active().await);
    shelf
        .execute(
            r#"INSERT INTO "Enrollment" (id, "amountMinor", "userId", "courseId")
               VALUES ('e', 1, 'u', 'a')"#,
        )
        .await;
    assert!(!is_active().await);
    shelf
        .execute(r#"UPDATE "Enrollment" SET status = 'Active'"#)
        .await;
    assert!(is_active().await);
    shelf
        .execute(r#"UPDATE "Enrollment" SET status = 'Cancelled'"#)
        .await;
    assert!(!is_active().await);
}

#[sqlx::test(migrations = "../../migrations")]
async fn finishing_a_lesson_twice_makes_one_row(pool: PgPool) {
    let shelf = Shelf::new(pool).await;
    let (user, lesson) = (UserId::new("u"), LessonId::new("a11"));
    for _ in 0..2 {
        shelf.learning.complete(&user, &lesson).await.unwrap();
    }
    let rows: i64 = sqlx::query_scalar(r#"SELECT count(*) FROM "LessonProgess" WHERE completed"#)
        .fetch_one(&shelf.pool)
        .await
        .unwrap();
    assert_eq!(rows, 1);
    let others = shelf.learning.completed(&UserId::new("v")).await.unwrap();
    assert!(others.is_empty());
}
