//! The page of one lesson.

use std::sync::Arc;

use backend_domain::{
    actor::Actor,
    courses::{course::Lesson, errors::lesson_not_found, ports::LessonReader},
    error::AppError,
    ids::LessonId,
    learning::{
        access::require_access,
        ports::{EnrollmentReader, ProgressRepository},
    },
};

/// Shows lessons to learners.
pub struct GetLesson {
    lessons: Arc<dyn LessonReader>,
    enrollments: Arc<dyn EnrollmentReader>,
    progress: Arc<dyn ProgressRepository>,
}

/// A lesson and what the learner did with it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LearnerLesson {
    /// The lesson.
    pub lesson: Lesson,
    /// Whether the learner has finished it.
    pub is_completed: bool,
}

impl GetLesson {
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

    /// The lesson with its text and video.
    ///
    /// # Errors
    ///
    /// `LESSON_NOT_FOUND` or `NOT_ENROLLED`.
    pub async fn execute(&self, actor: &Actor, id: &LessonId) -> Result<LearnerLesson, AppError> {
        let user = &actor.user_id;
        let lesson = self.lessons.find(id).await?.ok_or_else(lesson_not_found)?;
        let is_enrolled = self.enrollments.is_active(user, &lesson.course.id).await?;
        require_access(actor, is_enrolled)?;
        let is_completed = self.progress.completed(user).await?.contains(id);
        Ok(LearnerLesson {
            lesson,
            is_completed,
        })
    }
}
