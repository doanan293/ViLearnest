//! The import tools on real files and a real database.

use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

use backend_domain::{
    ids::UserId,
    imports::{
        course::ImportPlan,
        ports::{CourseImporter, CourseSource, TranslationStore},
        translations::{TextColumn, TextPlace, Translations, plan_translations},
    },
};
use backend_infra::{
    imports::{course_folder::CourseFolder, translation_file::read_translations},
    postgres::{course_importer::PgCourseImporter, translation_store::PgTranslationStore},
};
use sqlx::PgPool;

fn file(path: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(path)
}

fn folder() -> CourseFolder {
    let folder = file("tests/all/fixtures/prepared");
    CourseFolder::new(folder, &file("../../scripts/sample-courses.json")).unwrap()
}

fn plan(name: &str) -> ImportPlan {
    folder().read(name).unwrap().plan().unwrap()
}

#[test]
fn prepared_folders_are_read() {
    assert_eq!(folder().names().unwrap(), ["ai-fast", "other"]);
    let plan = plan("ai-fast");
    assert_eq!(
        (plan.draft.details.price, plan.draft.details.duration),
        (39, 7)
    );
    assert_eq!(plan.draft.details.title.vi.as_deref(), Some("AI Nhanh"));
    assert_eq!(plan.chapters.len(), 3);
    assert_eq!(
        plan.chapters[1].lessons[0].title.en.as_deref(),
        Some("Lesson 6: Git")
    );
    assert!(plan.files.iter().all(|file| file.path.is_file()));
    // Without decisions, everything comes from the manifest.
    let other = folder().read("other").unwrap();
    assert_eq!(
        (other.price, other.duration, other.category.as_str()),
        (0, 1, "Development")
    );
    assert_eq!(other.cover, None);
    assert_eq!(other.title.en.as_deref(), Some("Plain title"));
    assert!(folder().read("missing").is_err());
}

#[test]
fn the_real_files_can_be_read() {
    let texts = read_translations(&file("../../scripts/course-translations.json")).unwrap();
    assert_eq!(texts.len(), 5);
    assert!(texts["ai-fast"][&TextPlace::Lesson(1, 1)].contains_key(&TextColumn::TitleVi));
}

struct Desk {
    pool: PgPool,
    importer: PgCourseImporter,
}

impl Desk {
    async fn new(pool: PgPool) -> Self {
        let desk = Self {
            importer: PgCourseImporter::new(pool.clone()),
            pool,
        };
        desk.execute(r#"INSERT INTO "user" (id, name, email) VALUES ('an', 'An', 'an@b.co')"#)
            .await;
        desk
    }

    async fn execute(&self, sql: &'static str) {
        sqlx::raw_sql(sql).execute(&self.pool).await.unwrap();
    }

    async fn texts(&self, sql: &'static str) -> String {
        sqlx::query_scalar(sql).fetch_one(&self.pool).await.unwrap()
    }
}

const OUTLINE: &str = r#"SELECT string_agg(c.position || '.' || l.position || ' ' || l."titleEn", ', '
    ORDER BY c.position, l.position) FROM "Lesson" l JOIN "Chapter" c ON c.id = l."chapterId""#;

#[sqlx::test(migrations = "../../migrations")]
async fn a_course_is_replaced_until_somebody_has_it(pool: PgPool) {
    let desk = Desk::new(pool).await;
    let an = desk.importer.find_author("AN@b.co").await.unwrap().unwrap();
    assert_eq!(
        (an.as_str(), desk.importer.find_author("x").await.unwrap()),
        ("an", None)
    );
    let mut plan = plan("ai-fast");
    for _ in 0..2 {
        desk.importer.check_replaceable("ai-fast").await.unwrap();
        desk.importer.replace(&an, &plan).await.unwrap();
        assert_eq!(
            desk.texts(OUTLINE).await,
            "1.1 Lesson 1: Intro, 2.1 Lesson 6: Git"
        );
    }
    desk.execute(
        r#"INSERT INTO "Enrollment" (id, "userId", "courseId", "amountMinor")
           SELECT 'e', 'an', id, 1 FROM "Course""#,
    )
    .await;
    plan.draft.details.price = 1;
    for result in [
        desk.importer.check_replaceable("ai-fast").await,
        desk.importer.replace(&an, &plan).await,
    ] {
        assert_eq!(result.unwrap_err().code, "COURSE_HAS_ENROLLMENTS");
    }
    let price = desk.texts(r#"SELECT price::text FROM "Course""#).await;
    let enrollments = desk
        .texts(r#"SELECT count(*)::text FROM "Enrollment""#)
        .await;
    assert_eq!((price.as_str(), enrollments.as_str()), ("39", "1"));
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_failed_import_keeps_the_old_course(pool: PgPool) {
    let desk = Desk::new(pool).await;
    let (an, plan) = (UserId::new("an"), plan("ai-fast"));
    desk.importer.replace(&an, &plan).await.unwrap();
    assert!(
        desk.importer
            .replace(&UserId::new("nobody"), &plan)
            .await
            .is_err()
    );
    assert_eq!(
        desk.texts(OUTLINE).await,
        "1.1 Lesson 1: Intro, 2.1 Lesson 6: Git"
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn translations_leave_newer_edits_alone(pool: PgPool) {
    let desk = Desk::new(pool.clone()).await;
    desk.importer
        .replace(&UserId::new("an"), &plan("ai-fast"))
        .await
        .unwrap();
    let store = PgTranslationStore::new(pool);
    assert_eq!(store.load("missing").await.unwrap(), None);
    let title = |text: &str| BTreeMap::from([(TextColumn::TitleVi, text.to_owned())]);
    let wanted: Translations = BTreeMap::from([
        (TextPlace::Course, title("Mới")),
        (TextPlace::Chapter(1), title("Chương")),
        (TextPlace::Lesson(1, 1), title("Bài 1: Mở đầu")),
    ]);
    let rows = store.load("ai-fast").await.unwrap().unwrap();
    let changes = plan_translations("ai-fast", &wanted, &rows, true).unwrap();
    assert_eq!(changes.len(), 3);
    desk.execute(r#"UPDATE "Course" SET "titleVi" = 'Admin'"#)
        .await;
    let skipped = store.apply(&changes).await.unwrap();
    assert_eq!(skipped, changes[..1]);
    let titles = desk
        .texts(
            r#"SELECT concat_ws('|', co."titleVi", c."titleVi", l."titleVi") FROM "Course" co
               JOIN "Chapter" c ON c."courseId" = co.id JOIN "Lesson" l ON l."chapterId" = c.id
               WHERE c.position = 1"#,
        )
        .await;
    assert_eq!(titles, "Admin|Chương|Bài 1: Mở đầu");
}
