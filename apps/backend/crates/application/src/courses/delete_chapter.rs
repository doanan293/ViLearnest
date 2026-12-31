//! Removes a chapter.

use std::sync::Arc;

use backend_domain::{
    actor::Actor,
    courses::{errors::chapter_not_found, ports::CourseWriter},
    error::AppError,
    ids::ChapterId,
};

use crate::courses::CourseFiles;

/// Deletes chapters.
pub struct DeleteChapter {
    writer: Arc<dyn CourseWriter>,
    files: CourseFiles,
}

impl DeleteChapter {
    /// Needs the way to change them, and their files.
    pub fn new(writer: Arc<dyn CourseWriter>, files: CourseFiles) -> Self {
        Self { writer, files }
    }

    /// Deletes the chapter with everything in it.
    ///
    /// # Errors
    ///
    /// `ADMIN_REQUIRED` or `CHAPTER_NOT_FOUND`.
    pub async fn execute(&self, actor: &Actor, id: &ChapterId) -> Result<(), AppError> {
        actor.require_admin()?;
        let files = self.writer.delete_chapter(id).await?;
        self.files.clean(files.ok_or_else(chapter_not_found)?).await;
        Ok(())
    }
}
