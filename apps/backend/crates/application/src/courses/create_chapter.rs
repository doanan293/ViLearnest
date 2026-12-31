//! Adds a chapter.

use std::sync::Arc;

use backend_domain::{
    actor::Actor,
    courses::{
        course::{Chapter, check_name},
        errors::course_not_found,
        ports::CourseWriter,
    },
    error::AppError,
    ids::{ChapterId, CourseId},
    locale::LocalizedText,
    ports::IdGenerator,
};

/// Creates chapters.
pub struct CreateChapter {
    writer: Arc<dyn CourseWriter>,
    ids: Arc<dyn IdGenerator>,
}

impl CreateChapter {
    /// Needs the way to change them and a source of ids.
    pub fn new(writer: Arc<dyn CourseWriter>, ids: Arc<dyn IdGenerator>) -> Self {
        Self { writer, ids }
    }

    /// Adds a chapter after the others.
    ///
    /// # Errors
    ///
    /// `ADMIN_REQUIRED`, `TITLE_REQUIRED`, `INVALID_COURSE` or `COURSE_NOT_FOUND`.
    pub async fn execute(
        &self,
        actor: &Actor,
        course: &CourseId,
        title: LocalizedText,
    ) -> Result<Chapter, AppError> {
        actor.require_admin()?;
        check_name(&title)?;
        let id = ChapterId::new(self.ids.new_id());
        let position = self
            .writer
            .add_chapter(course, &id, &title)
            .await?
            .ok_or_else(course_not_found)?;
        Ok(Chapter {
            id,
            title,
            position,
            lessons: Vec::new(),
        })
    }
}
