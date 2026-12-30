//! Texts of courses, chapters and lessons, for the translation tool.

use async_trait::async_trait;
use backend_domain::{
    error::AppError,
    imports::{
        ports::TranslationStore,
        translations::{TextChange, TextColumn, TextPlace, TextRow, Texts},
    },
};
use sqlx::{AssertSqlSafe, PgPool};

use super::rows::database_error;

/// Works on the tables `Course`, `Chapter` and `Lesson`.
#[derive(Clone, Debug)]
pub struct PgTranslationStore {
    pool: PgPool,
}

impl PgTranslationStore {
    /// Works on `pool`.
    #[must_use]
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    async fn chapters_and_lessons(&self, course: &str) -> Result<Vec<TextRow>, AppError> {
        let chapters = sqlx::query!(
            r#"SELECT id, position, "titleEn" AS en, "titleVi" AS vi FROM "Chapter"
               WHERE "courseId" = $1 ORDER BY position"#,
            course
        )
        .fetch_all(&self.pool)
        .await
        .map_err(database_error)?;
        let lessons = sqlx::query!(
            r#"SELECT l.id, l.position, l."titleEn" AS en, l."titleVi" AS vi,
                      c.position AS chapter
               FROM "Lesson" l JOIN "Chapter" c ON c.id = l."chapterId"
               WHERE c."courseId" = $1 ORDER BY c.position, l.position"#,
            course
        )
        .fetch_all(&self.pool)
        .await
        .map_err(database_error)?;
        let chapters = chapters.into_iter().map(|row| TextRow {
            place: TextPlace::Chapter(row.position),
            id: row.id,
            texts: titles(row.en, row.vi),
        });
        let lessons = lessons.into_iter().map(|row| TextRow {
            place: TextPlace::Lesson(row.chapter, row.position),
            id: row.id,
            texts: titles(row.en, row.vi),
        });
        Ok(chapters.chain(lessons).collect())
    }
}

fn filled(texts: impl IntoIterator<Item = (TextColumn, Option<String>)>) -> Texts {
    let texts = texts.into_iter();
    let texts = texts.filter_map(|(column, text)| Some((column, text?)));
    texts.filter(|(_, text)| !text.is_empty()).collect()
}

fn titles(en: Option<String>, vi: Option<String>) -> Texts {
    filled([(TextColumn::TitleEn, en), (TextColumn::TitleVi, vi)])
}

fn table(place: TextPlace) -> &'static str {
    match place {
        TextPlace::Course => "Course",
        TextPlace::Chapter(_) => "Chapter",
        TextPlace::Lesson(..) => "Lesson",
    }
}

fn column(column: TextColumn) -> &'static str {
    match column {
        TextColumn::TitleEn => "titleEn",
        TextColumn::TitleVi => "titleVi",
        TextColumn::SmallDescriptionEn => "smallDescriptionEn",
        TextColumn::SmallDescriptionVi => "smallDescriptionVi",
        TextColumn::DescriptionEn => "descriptionEn",
        TextColumn::DescriptionVi => "descriptionVi",
    }
}

#[async_trait]
impl TranslationStore for PgTranslationStore {
    async fn load(&self, slug: &str) -> Result<Option<Vec<TextRow>>, AppError> {
        let course = sqlx::query!(
            r#"SELECT id, "titleEn" AS title_en, "titleVi" AS title_vi,
                      "smallDescriptionEn" AS small_en, "smallDescriptionVi" AS small_vi,
                      "descriptionEn" AS description_en, "descriptionVi" AS description_vi
               FROM "Course" WHERE slug = $1"#,
            slug
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(database_error)?;
        let Some(course) = course else {
            return Ok(None);
        };
        let mut rows = self.chapters_and_lessons(&course.id).await?;
        rows.push(TextRow {
            place: TextPlace::Course,
            id: course.id,
            texts: filled([
                (TextColumn::TitleEn, course.title_en),
                (TextColumn::TitleVi, course.title_vi),
                (TextColumn::SmallDescriptionEn, course.small_en),
                (TextColumn::SmallDescriptionVi, course.small_vi),
                (TextColumn::DescriptionEn, course.description_en),
                (TextColumn::DescriptionVi, course.description_vi),
            ]),
        });
        Ok(Some(rows))
    }

    async fn apply(&self, changes: &[TextChange]) -> Result<Vec<TextChange>, AppError> {
        let mut transaction = self.pool.begin().await.map_err(database_error)?;
        let mut skipped = Vec::new();
        for change in changes {
            let (table, column) = (table(change.place), column(change.column));
            // Both names come from the lists above, never from a file.
            let sql = format!(
                r#"UPDATE "{table}" SET "{column}" = $2
                   WHERE id = $1 AND NULLIF("{column}", '') IS NOT DISTINCT FROM $3"#
            );
            let result = sqlx::query(AssertSqlSafe(sql))
                .bind(&change.id)
                .bind(&change.to)
                .bind(&change.from)
                .execute(&mut *transaction)
                .await
                .map_err(database_error)?;
            if result.rows_affected() == 0 {
                skipped.push(change.clone());
            }
        }
        transaction.commit().await.map_err(database_error)?;
        Ok(skipped)
    }
}
