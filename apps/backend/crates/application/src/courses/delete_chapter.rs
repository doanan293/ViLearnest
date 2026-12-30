//! Removes a chapter.

use std::sync::Arc;

use backend_domain::{
    actor::Actor,
    courses::{errors::chapter_not_found, ports::CourseWriter},
    error::AppError,
    ids::ChapterId,
};

/// Deletes chapters.
pub struct DeleteChapter {
    writer: Arc<dyn CourseWriter>,
}

impl DeleteChapter {
    /// Needs the way to change them.
    pub fn new(writer: Arc<dyn CourseWriter>) -> Self {
        Self { writer }
    }

    /// Deletes the chapter with everything in it.
    ///
    /// # Errors
    ///
    /// `ADMIN_REQUIRED` or `CHAPTER_NOT_FOUND`.
    pub async fn execute(&self, actor: &Actor, id: &ChapterId) -> Result<(), AppError> {
        actor.require_admin()?;
        if self.writer.delete_chapter(id).await? {
            Ok(())
        } else {
            Err(chapter_not_found())
        }
    }
}
