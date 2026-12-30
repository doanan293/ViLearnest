//! Importing courses and translations.

use std::{
    collections::BTreeMap,
    path::PathBuf,
    sync::{Arc, Mutex},
};

use async_trait::async_trait;
use backend_application::imports::{
    apply_translations::{ApplyTranslations, TranslationOptions},
    import_course::ImportCourse,
};
use backend_domain::{
    courses::course::{CourseLevel, CourseStatus},
    error::AppError,
    ids::UserId,
    imports::{
        course::{ChapterStart, ImportPlan, MediaFile, PreparedCourse, PreparedLesson},
        ports::{CourseImporter, CourseSource, MediaStore, TranslationStore},
        translations::{TextChange, TextColumn, TextPlace, TextRow, Texts, Translations},
    },
    locale::LocalizedText,
};

fn text(en: &str, vi: &str) -> LocalizedText {
    let some = |text: &str| Some(text.to_owned()).filter(|text| !text.is_empty());
    LocalizedText {
        en: some(en),
        vi: some(vi),
    }
}

fn prepared() -> PreparedCourse {
    let lesson = |position: i32| PreparedLesson {
        title: text(&format!("part {position}"), ""),
        position,
        description: Some("# Title\n\nHello".to_owned()),
        video: PathBuf::from(format!("/x/videos/{position}.mp4")),
        thumbnail: (position == 1).then(|| PathBuf::from("/x/thumbnails/a.webp")),
    };
    let start = |title: &str, first_lesson| ChapterStart {
        title: text(title, ""),
        first_lesson,
    };
    PreparedCourse {
        slug: "rust".to_owned(),
        title: text("Rust", ""),
        small_description: text("Short", "Ngắn"),
        description: text("Long", ""),
        price: 19,
        duration: 2,
        level: CourseLevel::Beginner,
        category: "Dev".to_owned(),
        cover: Some(PathBuf::from("/x/videos/000-cover.jpg")),
        chapters: vec![start("Second", 3), start("First", 1)],
        lessons: (1..=4).map(lesson).collect(),
    }
}

/// One prepared course, one user, and what was uploaded and written.
#[derive(Default)]
struct Studio {
    course: Mutex<Option<PreparedCourse>>,
    is_taken: bool,
    uploads: Mutex<Vec<MediaFile>>,
    written: Mutex<Vec<ImportPlan>>,
}

impl CourseSource for Studio {
    fn read(&self, _: &str) -> Result<PreparedCourse, AppError> {
        Ok(self.course.lock().unwrap().clone().unwrap_or_else(prepared))
    }
}

#[async_trait]
impl CourseImporter for Studio {
    async fn find_author(&self, email: &str) -> Result<Option<UserId>, AppError> {
        Ok((email == "an@example.com").then(|| UserId::new("an")))
    }

    async fn check_replaceable(&self, _: &str) -> Result<(), AppError> {
        if self.is_taken {
            return Err(AppError::conflict("COURSE_HAS_ENROLLMENTS", "Taken"));
        }
        Ok(())
    }

    async fn replace(&self, _: &UserId, plan: &ImportPlan) -> Result<(), AppError> {
        self.written.lock().unwrap().push(plan.clone());
        Ok(())
    }
}

#[async_trait]
impl MediaStore for Studio {
    async fn upload(&self, file: &MediaFile) -> Result<(), AppError> {
        self.uploads.lock().unwrap().push(file.clone());
        Ok(())
    }
}

async fn import(studio: &Arc<Studio>, author: &str) -> Result<(), AppError> {
    ImportCourse::new(studio.clone(), studio.clone(), studio.clone())
        .execute("rust", author)
        .await
}

#[tokio::test]
async fn a_prepared_course_is_uploaded_and_written() {
    let studio = Arc::new(Studio::default());
    import(&studio, "an@example.com").await.unwrap();
    let uploads = studio.uploads.lock().unwrap();
    let first: Vec<_> = uploads
        .iter()
        .take(3)
        .map(|file| (file.key.as_str(), file.content_type))
        .collect();
    let expected = [
        ("courses/rust/cover.jpg", "image/jpeg"),
        ("courses/rust/videos/1-1.mp4", "video/mp4"),
        ("courses/rust/thumbnails/1-a.webp", "image/webp"),
    ];
    assert_eq!((first.as_slice(), uploads.len()), (&expected[..], 6));
    let written = studio.written.lock().unwrap();
    let ImportPlan {
        draft, chapters, ..
    } = &written[0];
    assert_eq!(draft.details.status, CourseStatus::Published);
    assert_eq!(draft.details.file_key, "courses/rust/cover.jpg");
    assert!(draft.description.en.as_ref().unwrap().contains("\"Long\""));
    assert_eq!(draft.description.vi, None);
    let titles: Vec<_> = chapters
        .iter()
        .map(|chapter| {
            let lessons = chapter
                .lessons
                .iter()
                .map(|lesson| lesson.title.en.clone().unwrap());
            (
                chapter.title.en.clone().unwrap(),
                lessons.collect::<Vec<_>>().join(", "),
            )
        })
        .collect();
    let expected = [
        (
            "First".to_owned(),
            "Lesson 1: Part 1, Lesson 2: Part 2".to_owned(),
        ),
        (
            "Second".to_owned(),
            "Lesson 3: Part 3, Lesson 4: Part 4".to_owned(),
        ),
    ];
    assert_eq!(titles, expected);
}

#[tokio::test]
async fn nothing_is_uploaded_for_a_course_that_cannot_be_written() {
    let without_cover = PreparedCourse {
        cover: None,
        ..prepared()
    };
    let without_title = PreparedCourse {
        title: LocalizedText::default(),
        ..prepared()
    };
    let taken = Studio {
        is_taken: true,
        ..Studio::default()
    };
    let with = |course| Studio {
        course: Mutex::new(Some(course)),
        ..Studio::default()
    };
    for (studio, author, code) in [
        (Studio::default(), "bo@example.com", "USER_NOT_FOUND"),
        (taken, "an@example.com", "COURSE_HAS_ENROLLMENTS"),
        (with(without_cover), "an@example.com", "INVALID_COURSE"),
        (with(without_title), "an@example.com", "TITLE_REQUIRED"),
    ] {
        let studio = Arc::new(studio);
        assert_eq!(import(&studio, author).await.unwrap_err().code, code);
        assert_eq!(studio.uploads.lock().unwrap().len(), 0);
        assert_eq!(studio.written.lock().unwrap().len(), 0);
    }
}

/// The stored texts of the course `ai-fast`, and what was written.
struct Shelf {
    rows: Vec<TextRow>,
    applied: Mutex<Vec<Vec<TextChange>>>,
}

#[async_trait]
impl TranslationStore for Shelf {
    async fn load(&self, slug: &str) -> Result<Option<Vec<TextRow>>, AppError> {
        Ok((slug == "ai-fast").then(|| self.rows.clone()))
    }

    async fn apply(&self, changes: &[TextChange]) -> Result<Vec<TextChange>, AppError> {
        self.applied.lock().unwrap().push(changes.to_vec());
        Ok(Vec::new())
    }
}

fn texts(list: &[(TextColumn, &str)]) -> Texts {
    list.iter()
        .map(|(column, text)| (*column, (*text).to_owned()))
        .collect()
}

fn shelf() -> Arc<Shelf> {
    let row = |place, id: &str, list: &[_]| TextRow {
        place,
        id: id.to_owned(),
        texts: texts(list),
    };
    let rows = vec![
        row(
            TextPlace::Course,
            "c",
            &[
                (TextColumn::TitleEn, "AI Fast"),
                (TextColumn::SmallDescriptionVi, "Video ngắn"),
            ],
        ),
        row(
            TextPlace::Chapter(1),
            "ch",
            &[(TextColumn::TitleVi, "Chương 1")],
        ),
        row(
            TextPlace::Lesson(1, 1),
            "l",
            &[(TextColumn::TitleVi, "Bài 1: The file")],
        ),
    ];
    Arc::new(Shelf {
        rows,
        applied: Mutex::default(),
    })
}

fn wanted(
    slug: &str,
    place: TextPlace,
    list: &[(TextColumn, &str)],
) -> BTreeMap<String, Translations> {
    BTreeMap::from([(slug.to_owned(), BTreeMap::from([(place, texts(list))]))])
}

#[tokio::test]
async fn only_missing_texts_are_filled() {
    let shelf = shelf();
    let apply = ApplyTranslations::new(shelf.clone());
    let list = [
        (TextColumn::TitleEn, "New"),
        (TextColumn::TitleVi, "AI Nhanh"),
        (TextColumn::SmallDescriptionVi, "Khác"),
    ];
    let wanted = wanted("ai-fast", TextPlace::Course, &list);
    let dry = TranslationOptions {
        is_dry_run: true,
        ..TranslationOptions::default()
    };
    let planned = apply.execute(&wanted, dry).await.unwrap().planned;
    let expected = TextChange {
        place: TextPlace::Course,
        id: "c".to_owned(),
        column: TextColumn::TitleVi,
        from: None,
        to: "AI Nhanh".to_owned(),
    };
    assert_eq!(planned, [expected]);
    assert_eq!(shelf.applied.lock().unwrap().len(), 0);
    apply
        .execute(&wanted, TranslationOptions::default())
        .await
        .unwrap();
    assert_eq!(*shelf.applied.lock().unwrap(), [planned]);
}

#[tokio::test]
async fn overwriting_replaces_texts_that_differ() {
    let shelf = shelf();
    let options = TranslationOptions {
        is_overwriting: true,
        ..TranslationOptions::default()
    };
    let list = [
        (TextColumn::TitleVi, "Bài 1: Tệp"),
        (TextColumn::TitleEn, ""),
    ];
    let wanted = wanted("ai-fast", TextPlace::Lesson(1, 1), &list);
    let report = ApplyTranslations::new(shelf)
        .execute(&wanted, options)
        .await
        .unwrap();
    assert_eq!(report.planned.len(), 1);
    assert_eq!(report.planned[0].from.as_deref(), Some("Bài 1: The file"));
}

#[tokio::test]
async fn an_unknown_place_is_named_and_nothing_is_written() {
    let shelf = shelf();
    let apply = ApplyTranslations::new(shelf.clone());
    for (slug, place, code, name) in [
        ("missing", TextPlace::Course, "COURSE_NOT_FOUND", "missing"),
        (
            "ai-fast",
            TextPlace::Chapter(9),
            "CHAPTER_NOT_FOUND",
            "ai-fast has no chapter 9",
        ),
        (
            "ai-fast",
            TextPlace::Lesson(1, 7),
            "LESSON_NOT_FOUND",
            "ai-fast has no lesson 1.7",
        ),
    ] {
        let wanted = wanted(slug, place, &[(TextColumn::TitleEn, "X")]);
        let error = apply
            .execute(&wanted, TranslationOptions::default())
            .await
            .unwrap_err();
        assert_eq!(error.code, code);
        assert!(error.detail.contains(name), "{}", error.detail);
    }
    assert_eq!(shelf.applied.lock().unwrap().len(), 0);
}
