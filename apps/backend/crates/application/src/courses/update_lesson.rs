//! Edits a lesson.

use std::sync::Arc;

use backend_domain::{
    actor::Actor,
    courses::{
        course::{Lesson, LessonChanges},
        errors::lesson_not_found,
        ports::{CourseWriter, LessonReader},
    },
    error::AppError,
    ids::LessonId,
};

/// Changes lessons.
pub struct UpdateLesson {
    lessons: Arc<dyn LessonReader>,
    writer: Arc<dyn CourseWriter>,
}

impl UpdateLesson {
    /// Needs the stored lessons and the way to change them.
    pub fn new(lessons: Arc<dyn LessonReader>, writer: Arc<dyn CourseWriter>) -> Self {
        Self { lessons, writer }
    }

    /// Changes what `changes` names and keeps the rest.
    ///
    /// # Errors
    ///
    /// `ADMIN_REQUIRED`, `TITLE_REQUIRED` or `LESSON_NOT_FOUND`.
    pub async fn execute(
        &self,
        actor: &Actor,
        id: &LessonId,
        changes: &LessonChanges,
    ) -> Result<Lesson, AppError> {
        actor.require_admin()?;
        let lesson = self.lessons.find(id).await?.ok_or_else(lesson_not_found)?;
        changes.check(&lesson)?;
        self.writer.update_lesson(id, changes).await?;
        self.lessons.find(id).await?.ok_or_else(lesson_not_found)
    }
}
