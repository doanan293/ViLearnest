//! Browsing courses, and managing them as an admin.

use std::{
    collections::HashSet,
    sync::{Arc, atomic::Ordering},
};

use backend_application::courses::{
    CourseFiles, create_chapter::CreateChapter, create_course::CreateCourse,
    create_lesson::CreateLesson, delete_chapter::DeleteChapter, delete_course::DeleteCourse,
    delete_lesson::DeleteLesson, get_admin_course::GetAdminCourse,
    get_admin_lesson::GetAdminLesson, get_course::GetCourse, list_admin_courses::ListAdminCourses,
    list_courses::ListCourses, list_recent_courses::ListRecentCourses,
    reorder_chapters::ReorderChapters, reorder_lessons::ReorderLessons,
    update_course::UpdateCourse, update_lesson::UpdateLesson,
};
use backend_domain::{
    actor::{Actor, Role},
    courses::{
        course::{
            Chapter, CourseDetails, CourseDraft, CourseLevel, CourseOutline, CourseStatus,
            LessonChanges, LessonTitle,
        },
        ordering::OrderItem,
    },
    error::AppError,
    ids::{ChapterId, CourseId, LessonId, UserId},
    locale::LocalizedText,
};

use crate::fakes::{FakeIds, courses::FakeCourses, profiles::FakeFiles};

pub(crate) fn actor(id: &str, role: Role) -> Actor {
    Actor {
        user_id: UserId::new(id),
        role,
    }
}

pub(crate) fn text(en: &str, vi: &str) -> LocalizedText {
    let filled = |text: &str| Some(text.to_owned()).filter(|text| !text.is_empty());
    LocalizedText {
        en: filled(en),
        vi: filled(vi),
    }
}

pub(crate) fn draft(slug: &str, status: CourseStatus) -> CourseDraft {
    CourseDraft {
        details: CourseDetails {
            title: text("Rust", "Rust (vi)"),
            small_description: LocalizedText::default(),
            file_key: "courses/rust.png".to_owned(),
            price: 99,
            duration: 10,
            level: CourseLevel::Beginner,
            category: "Development".to_owned(),
            slug: slug.to_owned(),
            status,
        },
        description: LocalizedText::default(),
    }
}

/// An admin at work.
pub(crate) struct Studio {
    pub(crate) store: Arc<FakeCourses>,
    storage: Arc<FakeFiles>,
    files: CourseFiles,
    ids: Arc<FakeIds>,
    admin: Actor,
}

impl Studio {
    pub(crate) fn new() -> Self {
        Self::with(FakeFiles::default())
    }

    fn with(storage: FakeFiles) -> Self {
        let storage = Arc::new(storage);
        Self {
            files: CourseFiles::new(storage.clone(), storage.clone()),
            storage,
            store: Arc::default(),
            ids: Arc::default(),
            admin: actor("admin", Role::Admin),
        }
    }

    pub(crate) async fn course(&self, slug: &str, status: CourseStatus) -> CourseOutline {
        self.create(draft(slug, status)).await.unwrap()
    }

    pub(crate) async fn create(&self, draft: CourseDraft) -> Result<CourseOutline, AppError> {
        CreateCourse::new(self.store.clone(), self.store.clone(), self.ids.clone())
            .execute(&self.admin, draft)
            .await
    }

    async fn chapter(&self, course: &str, title: LocalizedText) -> Result<Chapter, AppError> {
        CreateChapter::new(self.store.clone(), self.ids.clone())
            .execute(&self.admin, &CourseId::new(course), title)
            .await
    }

    pub(crate) async fn lesson(&self, course: &CourseId) -> LessonTitle {
        let chapter = self
            .chapter(course.as_str(), text("One", ""))
            .await
            .unwrap();
        CreateLesson::new(self.store.clone(), self.ids.clone())
            .execute(&self.admin, &chapter.id, text("Intro", "Mở đầu"))
            .await
            .unwrap()
    }
}

fn code<T: std::fmt::Debug>(result: Result<T, AppError>) -> &'static str {
    result.unwrap_err().code
}

#[tokio::test]
async fn visitors_see_only_published_courses() {
    let studio = Studio::new();
    for (slug, status) in [
        ("open", CourseStatus::Published),
        ("draft", CourseStatus::Draft),
        ("old", CourseStatus::Archived),
    ] {
        studio.course(slug, status).await;
    }
    let listed = ListCourses::new(studio.store.clone())
        .execute()
        .await
        .unwrap();
    let slugs = listed.iter().map(|course| course.details.slug.as_str());
    assert_eq!(slugs.collect::<Vec<_>>(), ["open"]);
    let get = GetCourse::new(studio.store.clone());
    assert!(get.execute("open").await.is_ok());
    for slug in ["draft", "old", "nothing"] {
        assert_eq!(code(get.execute(slug).await), "COURSE_NOT_FOUND");
    }
    let all = ListAdminCourses::new(studio.store.clone());
    assert_eq!(all.execute(&studio.admin).await.unwrap().len(), 3);
    let recent = ListRecentCourses::new(studio.store.clone());
    assert_eq!(recent.execute(&studio.admin).await.unwrap().len(), 2);
}

#[tokio::test]
async fn a_course_needs_a_title_and_a_free_slug() {
    let studio = Studio::new();
    let mut only_vietnamese = draft("one", CourseStatus::Draft);
    only_vietnamese.details.title = text("", "Tiếng Việt");
    studio.create(only_vietnamese.clone()).await.unwrap();
    let again = studio.create(draft("one", CourseStatus::Draft)).await;
    assert_eq!(code(again), "COURSE_SLUG_TAKEN");
    only_vietnamese.details.title = text(" ", "");
    assert_eq!(code(studio.create(only_vietnamese).await), "TITLE_REQUIRED");
}

#[tokio::test]
async fn updating_a_course_replaces_both_languages() {
    let studio = Studio::new();
    let id = studio.course("one", CourseStatus::Draft).await.course.id;
    let update = UpdateCourse::new(
        studio.store.clone(),
        studio.store.clone(),
        studio.files.clone(),
    );
    let mut change = draft("two", CourseStatus::Published);
    change.details.title = text("New", "Mới");
    let updated = update.execute(&studio.admin, &id, &change).await.unwrap();
    assert_eq!(updated.course.details, change.details);
    let missing = CourseId::new("nothing");
    let result = update.execute(&studio.admin, &missing, &change).await;
    assert_eq!(code(result), "COURSE_NOT_FOUND");
    change.details.price = -1;
    let result = update.execute(&studio.admin, &id, &change).await;
    assert_eq!(code(result), "INVALID_COURSE");
}

#[tokio::test]
async fn chapters_and_lessons_are_added_at_the_end() {
    let studio = Studio::new();
    let id = studio.course("one", CourseStatus::Draft).await.course.id;
    for position in 1..=2 {
        let chapter = studio
            .chapter(id.as_str(), text("", "Chương"))
            .await
            .unwrap();
        assert_eq!(
            (chapter.position, chapter.title),
            (position, text("", "Chương"))
        );
    }
    assert_eq!(
        code(studio.chapter(id.as_str(), text("", " ")).await),
        "TITLE_REQUIRED"
    );
    assert_eq!(
        code(studio.chapter("nothing", text("Abc", "")).await),
        "COURSE_NOT_FOUND"
    );
    let lessons = CreateLesson::new(studio.store.clone(), studio.ids.clone());
    let nowhere = ChapterId::new("nothing");
    let result = lessons
        .execute(&studio.admin, &nowhere, text("Abc", ""))
        .await;
    assert_eq!(code(result), "CHAPTER_NOT_FOUND");
}

#[tokio::test]
async fn saving_one_language_of_a_lesson_keeps_the_other() {
    let studio = Studio::new();
    let id = studio.course("one", CourseStatus::Draft).await.course.id;
    let lesson = studio.lesson(&id).await.id;
    let update = UpdateLesson::new(
        studio.store.clone(),
        studio.store.clone(),
        studio.files.clone(),
    );
    let changes = LessonChanges {
        title: text("Welcome", ""),
        video_key: Some("courses/a.mp4".to_owned()),
        ..LessonChanges::default()
    };
    let updated = update
        .execute(&studio.admin, &lesson, &changes)
        .await
        .unwrap();
    assert_eq!(updated.title, text("Welcome", "Mở đầu"));
    assert_eq!(updated.video_key.as_deref(), Some("courses/a.mp4"));

    let clear = |en: Option<&str>, vi: Option<&str>| LessonChanges {
        title: LocalizedText {
            en: en.map(str::to_owned),
            vi: vi.map(str::to_owned),
        },
        ..LessonChanges::default()
    };
    let changes = clear(Some(""), None);
    let updated = update
        .execute(&studio.admin, &lesson, &changes)
        .await
        .unwrap();
    assert_eq!(updated.title, text("", "Mở đầu"));
    let result = update
        .execute(&studio.admin, &lesson, &clear(None, Some(" ")))
        .await;
    assert_eq!(code(result), "TITLE_REQUIRED");
}

#[tokio::test]
async fn an_order_is_checked_against_the_course() {
    let studio = Studio::new();
    let id = studio.course("one", CourseStatus::Draft).await.course.id;
    let first = studio
        .chapter(id.as_str(), text("One", ""))
        .await
        .unwrap()
        .id;
    let second = studio
        .chapter(id.as_str(), text("Two", ""))
        .await
        .unwrap()
        .id;
    let item = |id: &ChapterId, position| OrderItem {
        id: id.to_string(),
        position,
    };
    let reorder = ReorderChapters::new(studio.store.clone());
    let swap = [item(&first, 2), item(&second, 1)];
    reorder.execute(&studio.admin, &id, &swap).await.unwrap();
    let get = GetAdminCourse::new(studio.store.clone());
    let chapters = get.execute(&studio.admin, &id).await.unwrap().chapters;
    let ids: Vec<_> = chapters.into_iter().map(|chapter| chapter.id).collect();
    assert_eq!(ids, [second, first.clone()]);
    for items in [
        vec![],
        vec![item(&first, 0)],
        vec![item(&first, 1), item(&first, 3)],
    ] {
        let result = reorder.execute(&studio.admin, &id, &items).await;
        assert_eq!(code(result), "INVALID_ORDER");
    }
}

#[tokio::test]
async fn files_that_are_replaced_or_deleted_are_cleared_away() {
    let studio = Studio::with(FakeFiles {
        missing: HashSet::from(["courses/gone.mp4".to_owned()]),
        ..FakeFiles::default()
    });
    let id = studio.course("one", CourseStatus::Draft).await.course.id;
    let lesson = studio.lesson(&id).await.id;
    let update = UpdateLesson::new(
        studio.store.clone(),
        studio.store.clone(),
        studio.files.clone(),
    );
    let video = |key: &str| LessonChanges {
        video_key: Some(key.to_owned()),
        ..LessonChanges::default()
    };
    for key in ["courses/1.mp4", "courses/1.mp4", "courses/2.mp4"] {
        let saved = update.execute(&studio.admin, &lesson, &video(key)).await;
        assert_eq!(saved.unwrap().video_key.as_deref(), Some(key));
    }
    let deleted = || studio.storage.deleted.lock().unwrap().clone();
    assert_eq!(deleted(), ["courses/1.mp4"]);

    // A page that was open since then still names an old file.
    let stale = video("courses/gone.mp4");
    let result = update.execute(&studio.admin, &lesson, &stale).await;
    assert_eq!(code(result), "FILE_MISSING");
    let only_title = LessonChanges {
        title: text("Welcome", ""),
        ..LessonChanges::default()
    };
    update
        .execute(&studio.admin, &lesson, &only_title)
        .await
        .unwrap();
    assert_eq!(deleted(), ["courses/1.mp4"]);

    DeleteLesson::new(studio.store.clone(), studio.files.clone())
        .execute(&studio.admin, &lesson)
        .await
        .unwrap();
    let mut change = draft("one", CourseStatus::Draft);
    change.details.file_key = "bruno-fixtures/other.png".to_owned();
    UpdateCourse::new(
        studio.store.clone(),
        studio.store.clone(),
        studio.files.clone(),
    )
    .execute(&studio.admin, &id, &change)
    .await
    .unwrap();
    // The second picture was not uploaded for a course, so it stays when the course goes.
    DeleteCourse::new(studio.store.clone(), studio.files.clone())
        .execute(&studio.admin, &id)
        .await
        .unwrap();
    let expected = ["courses/1.mp4", "courses/2.mp4", "courses/rust.png"];
    assert_eq!(deleted(), expected);
}

/// The name of a use case and the code of its answer.
type Reply = (&'static str, &'static str);

macro_rules! ask {
    ($actor:expr, $use_case:ident($($port:expr),*) $(, $input:expr)*) => {{
        let use_case = $use_case::new($($port.clone()),*);
        let result = use_case.execute($actor $(, $input)*).await;
        (stringify!($use_case), result.map_or_else(|error| error.code, |_| "OK"))
    }};
}

/// Every use case around courses, asked about one that does not exist.
async fn try_courses(studio: &Studio, actor: &Actor) -> Vec<Reply> {
    let (store, id) = (&studio.store, CourseId::new("x"));
    let change = draft("xyz", CourseStatus::Draft);
    let order = [OrderItem {
        id: "x".to_owned(),
        position: 1,
    }];
    vec![
        ask!(actor, GetAdminCourse(store), &id),
        ask!(
            actor,
            UpdateCourse(store, store, studio.files),
            &id,
            &change
        ),
        ask!(actor, DeleteCourse(store, studio.files), &id),
        ask!(
            actor,
            CreateChapter(store, studio.ids),
            &id,
            text("Abc", "")
        ),
        ask!(actor, ReorderChapters(store), &id, &order),
    ]
}

/// Every use case around chapters, asked about one that does not exist.
async fn try_chapters(studio: &Studio, actor: &Actor) -> Vec<Reply> {
    let (store, id) = (&studio.store, ChapterId::new("x"));
    let order = [OrderItem {
        id: "x".to_owned(),
        position: 1,
    }];
    vec![
        ask!(actor, DeleteChapter(store, studio.files), &id),
        ask!(actor, CreateLesson(store, studio.ids), &id, text("Abc", "")),
        ask!(actor, ReorderLessons(store), &id, &order),
    ]
}

/// Every use case around lessons, asked about one that does not exist.
async fn try_lessons(studio: &Studio, actor: &Actor) -> Vec<Reply> {
    let (store, id) = (&studio.store, LessonId::new("x"));
    vec![
        ask!(actor, GetAdminLesson(store), &id),
        ask!(
            actor,
            UpdateLesson(store, store, studio.files),
            &id,
            &LessonChanges::default()
        ),
        ask!(actor, DeleteLesson(store, studio.files), &id),
    ]
}

/// The use cases that need nothing to exist.
async fn try_others(studio: &Studio, actor: &Actor) -> Vec<Reply> {
    let store = &studio.store;
    vec![
        ask!(actor, ListAdminCourses(store)),
        ask!(actor, ListRecentCourses(store)),
        ask!(
            actor,
            CreateCourse(store, store, studio.ids),
            draft("xyz", CourseStatus::Draft)
        ),
    ]
}

#[tokio::test]
async fn learners_cannot_manage_courses() {
    let studio = Studio::new();
    let learner = actor("learner", Role::User);
    let mut replies = try_courses(&studio, &learner).await;
    replies.extend(try_chapters(&studio, &learner).await);
    replies.extend(try_lessons(&studio, &learner).await);
    replies.extend(try_others(&studio, &learner).await);
    assert_eq!(replies.len(), 14);
    for (name, code) in replies {
        assert_eq!(code, "ADMIN_REQUIRED", "{name}");
    }
    assert_eq!(studio.store.calls.load(Ordering::Relaxed), 0);
}

#[tokio::test]
async fn changing_something_that_is_gone_says_so() {
    let studio = Studio::new();
    let admin = &studio.admin;
    for (replies, expected) in [
        (try_courses(&studio, admin).await, "COURSE_NOT_FOUND"),
        (try_chapters(&studio, admin).await, "CHAPTER_NOT_FOUND"),
        (try_lessons(&studio, admin).await, "LESSON_NOT_FOUND"),
        (try_others(&studio, admin).await, "OK"),
    ] {
        for (name, code) in replies {
            assert_eq!(code, expected, "{name}");
        }
    }
}
