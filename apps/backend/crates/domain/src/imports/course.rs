//! Turns a prepared course into one that can be stored.

use std::path::{Path, PathBuf};

use super::text::{lesson_title, markdown_to_document};
use crate::{
    courses::course::{CourseDetails, CourseDraft, CourseLevel, CourseStatus, require_title},
    error::AppError,
    locale::LocalizedText,
};

/// A course on a disk.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PreparedCourse {
    /// The course's part of its web address.
    pub slug: String,
    /// The title.
    pub title: LocalizedText,
    /// One or two sentences.
    pub small_description: LocalizedText,
    /// The long description, in Markdown.
    pub description: LocalizedText,
    /// Whole dollars.
    pub price: i32,
    /// Hours.
    pub duration: i32,
    /// How hard it is.
    pub level: CourseLevel,
    /// The topic.
    pub category: String,
    /// The picture.
    pub cover: Option<PathBuf>,
    /// Where chapters start, in order. Empty means one chapter for everything.
    pub chapters: Vec<ChapterStart>,
    /// All lessons, in order.
    pub lessons: Vec<PreparedLesson>,
}

/// A chapter and its first lesson.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ChapterStart {
    /// The title.
    pub title: LocalizedText,
    /// The place in the course of its first lesson.
    pub first_lesson: i32,
}

/// A lesson on a disk.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PreparedLesson {
    /// The title, without a number.
    pub title: LocalizedText,
    /// Its place in the course, from 1.
    pub position: i32,
    /// The text in Markdown. Prepared lessons are in English.
    pub description: Option<String>,
    /// The video.
    pub video: PathBuf,
    /// The picture of the video.
    pub thumbnail: Option<PathBuf>,
}

/// Everything to upload and to write.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ImportPlan {
    /// The course.
    pub draft: CourseDraft,
    /// In order.
    pub chapters: Vec<ImportedChapter>,
    /// Uploaded before anything is written.
    pub files: Vec<MediaFile>,
}

/// A chapter to write. Its place follows from the order.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ImportedChapter {
    /// The title.
    pub title: LocalizedText,
    /// In order.
    pub lessons: Vec<ImportedLesson>,
}

/// A lesson to write. Its place follows from the order.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ImportedLesson {
    /// The title, with its number in the course.
    pub title: LocalizedText,
    /// The text, a rich-text document.
    pub description: LocalizedText,
    /// The stored picture of the video.
    pub thumbnail_key: Option<String>,
    /// The stored video.
    pub video_key: String,
}

/// A file and where it is stored.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MediaFile {
    /// On the disk.
    pub path: PathBuf,
    /// In the storage.
    pub key: String,
    /// What kind of file it is.
    pub content_type: &'static str,
}

impl PreparedCourse {
    /// Decides what to upload and to write.
    ///
    /// # Errors
    ///
    /// `TITLE_REQUIRED` or `INVALID_COURSE`.
    pub fn plan(self) -> Result<ImportPlan, AppError> {
        let folder = format!("courses/{}", self.slug);
        let mut files = Vec::new();
        let cover = self.cover.ok_or_else(|| {
            let detail = "a prepared course needs a cover: videos/000-*.jpg";
            AppError::invalid_input("INVALID_COURSE", detail)
        })?;
        let file_key = add_file(&mut files, cover, format!("{folder}/cover.jpg"));
        let mut chapters = empty_chapters(self.chapters);
        for lesson in self.lessons {
            require_title(&lesson.title)?;
            let last = chapters
                .iter()
                .rposition(|(first, _)| *first <= lesson.position)
                .unwrap_or_default();
            if let Some((_, chapter)) = chapters.get_mut(last) {
                chapter
                    .lessons
                    .push(import_lesson(lesson, &folder, &mut files));
            }
        }
        let draft = CourseDraft {
            details: CourseDetails {
                title: self.title,
                small_description: self.small_description,
                file_key,
                price: self.price,
                duration: self.duration,
                level: self.level,
                category: self.category,
                slug: self.slug,
                status: CourseStatus::Published,
            },
            description: documents(&self.description),
        };
        draft.check()?;
        let chapters = chapters.into_iter().map(|(_, chapter)| chapter).collect();
        Ok(ImportPlan {
            draft,
            chapters,
            files,
        })
    }
}

fn empty_chapters(mut starts: Vec<ChapterStart>) -> Vec<(i32, ImportedChapter)> {
    if starts.is_empty() {
        starts.push(ChapterStart {
            title: LocalizedText {
                en: Some("Course content".to_owned()),
                vi: Some("Nội dung khóa học".to_owned()),
            },
            first_lesson: 1,
        });
    }
    starts.sort_by_key(|start| start.first_lesson);
    let chapters = starts.into_iter().map(|start| {
        let chapter = ImportedChapter {
            title: start.title,
            lessons: Vec::new(),
        };
        (start.first_lesson, chapter)
    });
    chapters.collect()
}

fn import_lesson(
    lesson: PreparedLesson,
    folder: &str,
    files: &mut Vec<MediaFile>,
) -> ImportedLesson {
    let position = lesson.position;
    let mut add = |path: PathBuf, kind: &str| {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        let key = format!("{folder}/{kind}/{position}-{name}");
        add_file(files, path, key)
    };
    ImportedLesson {
        title: lesson_title(&lesson.title, position),
        description: LocalizedText {
            en: lesson.description.as_deref().map(markdown_to_document),
            vi: None,
        },
        video_key: add(lesson.video, "videos"),
        thumbnail_key: lesson.thumbnail.map(|path| add(path, "thumbnails")),
    }
}

fn add_file(files: &mut Vec<MediaFile>, path: PathBuf, key: String) -> String {
    files.push(MediaFile {
        content_type: content_type(&path),
        path,
        key: key.clone(),
    });
    key
}

fn content_type(path: &Path) -> &'static str {
    let extension = path.extension().unwrap_or_default().to_string_lossy();
    match extension.to_lowercase().as_str() {
        "mp4" => "video/mp4",
        "webm" => "video/webm",
        "jpg" | "jpeg" => "image/jpeg",
        "png" => "image/png",
        "webp" => "image/webp",
        _ => "application/octet-stream",
    }
}

fn documents(markdown: &LocalizedText) -> LocalizedText {
    LocalizedText {
        en: markdown.en.as_deref().map(markdown_to_document),
        vi: markdown.vi.as_deref().map(markdown_to_document),
    }
}
