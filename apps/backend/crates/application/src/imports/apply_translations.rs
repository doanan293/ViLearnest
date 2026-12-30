//! Adds missing translations to stored courses.

use std::{collections::BTreeMap, sync::Arc};

use backend_domain::{
    error::AppError,
    imports::{
        ports::TranslationStore,
        translations::{TextChange, Translations, plan_translations},
    },
};

/// Plans and writes translations.
pub struct ApplyTranslations {
    store: Arc<dyn TranslationStore>,
}

/// How to treat texts.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct TranslationOptions {
    /// Only say what would change.
    pub is_dry_run: bool,
    /// Also replace texts that are there.
    pub is_overwriting: bool,
}

/// What happened.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct TranslationReport {
    /// What was to change.
    pub planned: Vec<TextChange>,
    /// What was left alone, because somebody edited it in the meantime.
    pub skipped: Vec<TextChange>,
}

impl ApplyTranslations {
    /// Needs the stored texts.
    pub fn new(store: Arc<dyn TranslationStore>) -> Self {
        Self { store }
    }

    /// Writes the wanted texts of all courses, given by slug, or none of them.
    ///
    /// # Errors
    ///
    /// `COURSE_NOT_FOUND`, `CHAPTER_NOT_FOUND` or `LESSON_NOT_FOUND`.
    pub async fn execute(
        &self,
        wanted: &BTreeMap<String, Translations>,
        options: TranslationOptions,
    ) -> Result<TranslationReport, AppError> {
        let mut planned = Vec::new();
        for (slug, texts) in wanted {
            let rows = self.store.load(slug).await?.ok_or_else(|| {
                AppError::not_found("COURSE_NOT_FOUND", format!("there is no course {slug}"))
            })?;
            planned.extend(plan_translations(
                slug,
                texts,
                &rows,
                options.is_overwriting,
            )?);
        }
        let skipped = if options.is_dry_run || planned.is_empty() {
            Vec::new()
        } else {
            self.store.apply(&planned).await?
        };
        Ok(TranslationReport { planned, skipped })
    }
}
