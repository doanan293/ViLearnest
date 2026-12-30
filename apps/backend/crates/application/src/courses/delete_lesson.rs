//! Removes a lesson.

use std::sync::Arc;

use backend_domain::{
    actor::Actor,
    courses::{errors::lesson_not_found, ports::CourseWriter},
    error::AppError,
    ids::LessonId,
};

/// Deletes lessons.
pub struct DeleteLesson {
    writer: Arc<dyn CourseWriter>,
}

impl DeleteLesson {
    /// Needs the way to change them.
    pub fn new(writer: Arc<dyn CourseWriter>) -> Self {
        Self { writer }
    }

    /// Deletes the lesson with everything in it.
    ///
    /// # Errors
    ///
    /// `ADMIN_REQUIRED` or `LESSON_NOT_FOUND`.
    pub async fn execute(&self, actor: &Actor, id: &LessonId) -> Result<(), AppError> {
        actor.require_admin()?;
        if self.writer.delete_lesson(id).await? {
            Ok(())
        } else {
            Err(lesson_not_found())
        }
    }
}
