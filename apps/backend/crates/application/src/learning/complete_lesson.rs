//! Finishes a lesson.

use std::sync::Arc;

use backend_domain::{
    actor::Actor,
    courses::{errors::lesson_not_found, ports::LessonReader},
    error::AppError,
    ids::LessonId,
    learning::{
        access::require_access,
        ports::{EnrollmentReader, ProgressRepository},
    },
};

/// Marks lessons as finished.
pub struct CompleteLesson {
    lessons: Arc<dyn LessonReader>,
    enrollments: Arc<dyn EnrollmentReader>,
    progress: Arc<dyn ProgressRepository>,
}

impl CompleteLesson {
    /// Needs the stored lessons, who has which course, and the finished lessons.
    pub fn new(
        lessons: Arc<dyn LessonReader>,
        enrollments: Arc<dyn EnrollmentReader>,
        progress: Arc<dyn ProgressRepository>,
    ) -> Self {
        Self {
            lessons,
            enrollments,
            progress,
        }
    }

    /// Marks the lesson as finished. Doing it twice is fine.
    ///
    /// # Errors
    ///
    /// `LESSON_NOT_FOUND` or `NOT_ENROLLED`.
    pub async fn execute(&self, actor: &Actor, id: &LessonId) -> Result<(), AppError> {
        let user = &actor.user_id;
        let lesson = self.lessons.find(id).await?.ok_or_else(lesson_not_found)?;
        let is_enrolled = self.enrollments.is_active(user, &lesson.course.id).await?;
        require_access(actor, is_enrolled)?;
        self.progress.complete(user, id).await
    }
}
