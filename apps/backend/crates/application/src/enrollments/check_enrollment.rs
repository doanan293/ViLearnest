//! Tells whether a learner has a course.

use std::sync::Arc;

use backend_domain::{
    actor::Actor, error::AppError, ids::CourseId, learning::ports::EnrollmentReader,
};

/// Answers for the button on the page of a course.
pub struct CheckEnrollment {
    enrollments: Arc<dyn EnrollmentReader>,
}

impl CheckEnrollment {
    /// Needs to know who has which course.
    pub fn new(enrollments: Arc<dyn EnrollmentReader>) -> Self {
        Self { enrollments }
    }

    /// Whether the learner has the course now. An unknown course is one that they do not have.
    ///
    /// # Errors
    ///
    /// Only when the database fails.
    pub async fn execute(&self, actor: &Actor, course: &CourseId) -> Result<bool, AppError> {
        self.enrollments.is_active(&actor.user_id, course).await
    }
}
