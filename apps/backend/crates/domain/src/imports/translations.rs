//! Adds missing translations without touching what an admin wrote.

use std::collections::BTreeMap;

use crate::{courses::errors::course_not_found, error::AppError};

/// A text of a course, chapter or lesson. Chapters and lessons have only titles.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum TextColumn {
    /// The English title.
    TitleEn,
    /// The Vietnamese title.
    TitleVi,
    /// The short description in English.
    SmallDescriptionEn,
    /// The short description in Vietnamese.
    SmallDescriptionVi,
    /// The long description in English.
    DescriptionEn,
    /// The long description in Vietnamese.
    DescriptionVi,
}

/// Where a text is. Positions count from 1.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum TextPlace {
    /// In the course.
    Course,
    /// In a chapter.
    Chapter(i32),
    /// In a lesson, after the position of its chapter.
    Lesson(i32, i32),
}

/// Texts by column.
pub type Texts = BTreeMap<TextColumn, String>;
/// The wanted texts of a course.
pub type Translations = BTreeMap<TextPlace, Texts>;

/// What is stored now. Empty texts are left out.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TextRow {
    /// Where it is in the course.
    pub place: TextPlace,
    /// The id of the course, chapter or lesson.
    pub id: String,
    /// Its texts.
    pub texts: Texts,
}

/// One text to write.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TextChange {
    /// Where.
    pub place: TextPlace,
    /// The id of the course, chapter or lesson.
    pub id: String,
    /// Which text.
    pub column: TextColumn,
    /// What is there now.
    pub from: Option<String>,
    /// What will be there.
    pub to: String,
}

/// Compares the wanted texts of the course `slug` with its stored `rows`. A text that is there
/// stays, unless `overwrite` is set.
///
/// # Errors
///
/// `COURSE_NOT_FOUND`, `CHAPTER_NOT_FOUND` or `LESSON_NOT_FOUND`, with the place in the text.
pub fn plan_translations(
    slug: &str,
    wanted: &Translations,
    rows: &[TextRow],
    overwrite: bool,
) -> Result<Vec<TextChange>, AppError> {
    let mut changes = Vec::new();
    for (place, texts) in wanted {
        let row = rows
            .iter()
            .find(|row| row.place == *place)
            .ok_or_else(|| missing(slug, *place))?;
        for (column, to) in texts {
            let from = row.texts.get(column);
            let is_done = to.is_empty() || from == Some(to) || (from.is_some() && !overwrite);
            if !is_done {
                changes.push(TextChange {
                    place: *place,
                    id: row.id.clone(),
                    column: *column,
                    from: from.cloned(),
                    to: to.clone(),
                });
            }
        }
    }
    Ok(changes)
}

fn missing(slug: &str, place: TextPlace) -> AppError {
    match place {
        TextPlace::Course => course_not_found(),
        TextPlace::Chapter(chapter) => AppError::not_found(
            "CHAPTER_NOT_FOUND",
            format!("{slug} has no chapter {chapter}"),
        ),
        TextPlace::Lesson(chapter, lesson) => {
            let detail = format!("{slug} has no lesson {chapter}.{lesson}");
            AppError::not_found("LESSON_NOT_FOUND", detail)
        }
    }
}
