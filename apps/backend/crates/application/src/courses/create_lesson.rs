//! Adds a lesson.

use std::sync::Arc;

use backend_domain::{
    actor::Actor,
    courses::{
        course::{LessonTitle, check_name},
        errors::chapter_not_found,
        ports::CourseWriter,
    },
    error::AppError,
    ids::{ChapterId, LessonId},
    locale::LocalizedText,
    ports::IdGenerator,
};

/// Creates lessons.
pub struct CreateLesson {
    writer: Arc<dyn CourseWriter>,
    ids: Arc<dyn IdGenerator>,
}

impl CreateLesson {
    /// Needs the way to change them and a source of ids.
    pub fn new(writer: Arc<dyn CourseWriter>, ids: Arc<dyn IdGenerator>) -> Self {
        Self { writer, ids }
    }

    /// Adds an empty lesson after the others.
    ///
    /// # Errors
    ///
    /// `ADMIN_REQUIRED`, `TITLE_REQUIRED`, `INVALID_COURSE` or `CHAPTER_NOT_FOUND`.
    pub async fn execute(
        &self,
        actor: &Actor,
        chapter: &ChapterId,
        title: LocalizedText,
    ) -> Result<LessonTitle, AppError> {
        actor.require_admin()?;
        check_name(&title)?;
        let id = LessonId::new(self.ids.new_id());
        let position = self
            .writer
            .add_lesson(chapter, &id, &title)
            .await?
            .ok_or_else(chapter_not_found)?;
        Ok(LessonTitle {
            id,
            title,
            position,
        })
    }
}
