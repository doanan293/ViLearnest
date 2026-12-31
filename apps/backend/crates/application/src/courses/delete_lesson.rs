//! Removes a lesson.

use std::sync::Arc;

use backend_domain::{
    actor::Actor,
    courses::{errors::lesson_not_found, ports::CourseWriter},
    error::AppError,
    ids::LessonId,
};

use crate::courses::CourseFiles;

/// Deletes lessons.
pub struct DeleteLesson {
    writer: Arc<dyn CourseWriter>,
    files: CourseFiles,
}

impl DeleteLesson {
    /// Needs the way to change them, and their files.
    pub fn new(writer: Arc<dyn CourseWriter>, files: CourseFiles) -> Self {
        Self { writer, files }
    }

    /// Deletes the lesson with everything in it.
    ///
    /// # Errors
    ///
    /// `ADMIN_REQUIRED` or `LESSON_NOT_FOUND`.
    pub async fn execute(&self, actor: &Actor, id: &LessonId) -> Result<(), AppError> {
        actor.require_admin()?;
        let files = self.writer.delete_lesson(id).await?;
        self.files.clean(files.ok_or_else(lesson_not_found)?).await;
        Ok(())
    }
}
