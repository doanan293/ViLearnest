//! Courses that `prepare-youtube-sample-courses.mjs` wrote: a folder for each, with a
//! `manifest.json`.

use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
};

use backend_domain::{
    courses::course::CourseLevel,
    error::AppError,
    imports::{
        course::{ChapterStart, PreparedCourse, PreparedLesson},
        ports::CourseSource,
    },
    locale::LocalizedText,
};
use serde::Deserialize;

use super::{read_json, unreadable};

const COVER_PREFIX: &str = "000-";

/// Reads courses below one folder.
#[derive(Debug)]
pub struct CourseFolder {
    folder: PathBuf,
    settings: HashMap<String, CourseSettings>,
}

/// A text in both languages. Older manifests have one text, which is English.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(untagged)]
enum ManifestText {
    English(String),
    Both {
        en: Option<String>,
        vi: Option<String>,
    },
    #[default]
    Missing,
}

impl From<ManifestText> for LocalizedText {
    fn from(text: ManifestText) -> Self {
        let filled = |text: Option<String>| text.filter(|text| !text.is_empty());
        match text {
            ManifestText::English(en) => Self {
                en: filled(Some(en)),
                vi: None,
            },
            ManifestText::Both { en, vi } => Self {
                en: filled(en),
                vi: filled(vi),
            },
            ManifestText::Missing => Self::default(),
        }
    }
}

/// One of the categories that the admin form offers.
const DEFAULT_CATEGORY: &str = "Development";

/// The admin form accepts whole hours, from 1.
fn shortest_duration() -> i32 {
    1
}

/// What people decided about a course, which its manifest cannot know.
#[derive(Clone, Debug, Deserialize)]
struct CourseSettings {
    category: String,
    level: String,
    price: i32,
    #[serde(default)]
    chapters: Vec<ChapterSettings>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ChapterSettings {
    title: ManifestText,
    start_position: i32,
}

#[derive(Deserialize)]
struct Manifest {
    course: ManifestCourse,
    chapters: Vec<ManifestChapter>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ManifestCourse {
    title: ManifestText,
    slug: String,
    #[serde(default)]
    small_description: ManifestText,
    description_markdown_path: Option<PathBuf>,
    description_markdown_path_vi: Option<PathBuf>,
    category: Option<String>,
    level: Option<String>,
    #[serde(default)]
    price: i32,
    /// Hours.
    #[serde(default = "shortest_duration")]
    duration: i32,
}

#[derive(Deserialize)]
struct ManifestChapter {
    #[serde(default)]
    lessons: Vec<ManifestLesson>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ManifestLesson {
    title: ManifestText,
    position: i32,
    video_file: PathBuf,
    thumbnail_file: Option<PathBuf>,
    description_markdown_path: Option<PathBuf>,
}

impl CourseFolder {
    /// Reads courses below `folder`. `settings` is the path of `sample-courses.json`.
    ///
    /// # Errors
    ///
    /// When the settings cannot be read.
    pub fn new(folder: PathBuf, settings: &Path) -> Result<Self, AppError> {
        Ok(Self {
            folder,
            settings: read_json(settings)?,
        })
    }

    /// The names of all courses, sorted.
    ///
    /// # Errors
    ///
    /// When the folder cannot be read.
    pub fn names(&self) -> Result<Vec<String>, AppError> {
        let entries =
            fs::read_dir(&self.folder).map_err(|error| unreadable(&self.folder, &error))?;
        let mut names: Vec<String> = entries
            .filter_map(Result::ok)
            .filter(|entry| entry.path().join("manifest.json").is_file())
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        Ok(names)
    }
}

impl CourseSource for CourseFolder {
    fn read(&self, name: &str) -> Result<PreparedCourse, AppError> {
        let folder = self.folder.join(name);
        let Manifest { course, chapters } = read_json(&folder.join("manifest.json"))?;
        let settings = self.settings.get(name).cloned();
        let settings = settings.unwrap_or_else(|| CourseSettings {
            category: course
                .category
                .unwrap_or_else(|| DEFAULT_CATEGORY.to_owned()),
            level: course.level.unwrap_or_else(|| "Beginner".to_owned()),
            price: course.price,
            chapters: Vec::new(),
        });
        let level = CourseLevel::parse(&settings.level).ok_or_else(|| {
            let detail = format!("{name} has the unknown level {}", settings.level);
            AppError::invalid_input("INVALID_COURSE", detail)
        })?;
        let text_file = course.description_markdown_path;
        let text_file = text_file.unwrap_or_else(|| PathBuf::from("course.md"));
        let chapters_of_lessons = chapters.into_iter().flat_map(|chapter| chapter.lessons);
        Ok(PreparedCourse {
            slug: course.slug,
            title: course.title.into(),
            small_description: course.small_description.into(),
            description: LocalizedText {
                en: read_text(&folder, Some(text_file)),
                vi: read_text(&folder, course.description_markdown_path_vi),
            },
            price: settings.price,
            duration: course.duration,
            level,
            category: settings.category,
            cover: find_cover(&folder),
            chapters: settings
                .chapters
                .into_iter()
                .map(ChapterStart::from)
                .collect(),
            lessons: chapters_of_lessons
                .map(|lesson| lesson.prepare(&folder))
                .collect(),
        })
    }
}

impl From<ChapterSettings> for ChapterStart {
    fn from(settings: ChapterSettings) -> Self {
        Self {
            title: settings.title.into(),
            first_lesson: settings.start_position,
        }
    }
}

impl ManifestLesson {
    fn prepare(self, folder: &Path) -> PreparedLesson {
        PreparedLesson {
            title: self.title.into(),
            position: self.position,
            description: read_text(folder, self.description_markdown_path),
            video: folder.join(self.video_file),
            thumbnail: self.thumbnail_file.map(|file| folder.join(file)),
        }
    }
}

/// A missing text is no error: not every video has one.
fn read_text(folder: &Path, file: Option<PathBuf>) -> Option<String> {
    fs::read_to_string(folder.join(file?)).ok()
}

/// The picture of the playlist, which has the number 0.
fn find_cover(folder: &Path) -> Option<PathBuf> {
    let entries = fs::read_dir(folder.join("videos")).ok()?;
    let mut files = entries.filter_map(|entry| Some(entry.ok()?.path()));
    files.find(|file| {
        let name = file.file_name().unwrap_or_default().to_string_lossy();
        let extension = file.extension().unwrap_or_default();
        name.starts_with(COVER_PREFIX) && ["jpg", "jpeg", "png"].iter().any(|one| extension == *one)
    })
}
