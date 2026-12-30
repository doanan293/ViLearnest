//! A lesson for editing.

use std::sync::Arc;

use backend_domain::{
    actor::Actor,
    courses::{course::Lesson, errors::lesson_not_found, ports::LessonReader},
    error::AppError,
    ids::LessonId,
};

/// Shows a lesson to an admin.
pub struct GetAdminLesson {
    lessons: Arc<dyn LessonReader>,
}

impl GetAdminLesson {
    /// Needs the stored lessons.
    pub fn new(lessons: Arc<dyn LessonReader>) -> Self {
        Self { lessons }
    }

    /// The lesson in both languages.
    ///
    /// # Errors
    ///
    /// `ADMIN_REQUIRED` or `LESSON_NOT_FOUND`.
    pub async fn execute(&self, actor: &Actor, id: &LessonId) -> Result<Lesson, AppError> {
        actor.require_admin()?;
        self.lessons.find(id).await?.ok_or_else(lesson_not_found)
    }
}
