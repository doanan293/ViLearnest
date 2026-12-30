//! The file `course-translations.json`.

use std::{collections::BTreeMap, path::Path};

use backend_domain::{
    error::AppError,
    imports::translations::{TextColumn, TextPlace, Texts, Translations},
};
use serde::Deserialize;

use super::read_json;

#[derive(Clone, Copy, Deserialize, Eq, Ord, PartialEq, PartialOrd)]
#[serde(rename_all = "camelCase")]
enum Column {
    TitleEn,
    TitleVi,
    SmallDescriptionEn,
    SmallDescriptionVi,
    DescriptionEn,
    DescriptionVi,
}

impl From<Column> for TextColumn {
    fn from(column: Column) -> Self {
        match column {
            Column::TitleEn => Self::TitleEn,
            Column::TitleVi => Self::TitleVi,
            Column::SmallDescriptionEn => Self::SmallDescriptionEn,
            Column::SmallDescriptionVi => Self::SmallDescriptionVi,
            Column::DescriptionEn => Self::DescriptionEn,
            Column::DescriptionVi => Self::DescriptionVi,
        }
    }
}

type FileTexts = BTreeMap<Column, String>;

/// Chapters have their position as key, lessons `<chapter>.<lesson>`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Entry {
    course: FileTexts,
    chapters: BTreeMap<String, FileTexts>,
    lessons: BTreeMap<String, FileTexts>,
}

/// Reads the wanted texts of every course, by slug.
///
/// # Errors
///
/// When the file cannot be read, or a position is not a number.
pub fn read_translations(path: &Path) -> Result<BTreeMap<String, Translations>, AppError> {
    let entries: BTreeMap<String, Entry> = read_json(path)?;
    let courses = entries.into_iter().map(|(slug, entry)| {
        let translations = entry.translations(&slug)?;
        Ok((slug, translations))
    });
    courses.collect()
}

impl Entry {
    fn translations(self, slug: &str) -> Result<Translations, AppError> {
        let mut all = BTreeMap::from([(TextPlace::Course, texts(self.course))]);
        for (key, titles) in self.chapters {
            let chapter = key.parse().map_err(|_| bad_key(slug, &key))?;
            all.insert(TextPlace::Chapter(chapter), texts(titles));
        }
        for (key, titles) in self.lessons {
            let place = lesson_place(&key).ok_or_else(|| bad_key(slug, &key))?;
            all.insert(place, texts(titles));
        }
        Ok(all)
    }
}

fn lesson_place(key: &str) -> Option<TextPlace> {
    let (chapter, lesson) = key.split_once('.')?;
    Some(TextPlace::Lesson(
        chapter.parse().ok()?,
        lesson.parse().ok()?,
    ))
}

fn bad_key(slug: &str, key: &str) -> AppError {
    AppError::invalid_input("INVALID_COURSE", format!("{slug} has the wrong key {key}"))
}

fn texts(texts: FileTexts) -> Texts {
    let texts = texts.into_iter();
    texts.map(|(column, text)| (column.into(), text)).collect()
}
