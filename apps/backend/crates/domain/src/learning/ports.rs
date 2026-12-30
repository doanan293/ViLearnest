//! What the learning rules need from the outside.

use std::collections::HashSet;

use async_trait::async_trait;

use crate::{
    error::AppError,
    ids::{CourseId, LessonId, UserId},
};

/// Reads who has which course.
#[async_trait]
pub trait EnrollmentReader: Send + Sync {
    /// Whether the user has the course now.
    async fn is_active(&self, user: &UserId, course: &CourseId) -> Result<bool, AppError>;
}

/// Keeps which lessons a learner has finished.
#[async_trait]
pub trait ProgressRepository: Send + Sync {
    /// All lessons that the user has finished.
    async fn completed(&self, user: &UserId) -> Result<HashSet<LessonId>, AppError>;

    /// Marks a lesson as finished. Doing it twice changes nothing.
    async fn complete(&self, user: &UserId, lesson: &LessonId) -> Result<(), AppError>;
}
