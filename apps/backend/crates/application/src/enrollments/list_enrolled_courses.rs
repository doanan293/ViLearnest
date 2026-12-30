//! The learner's own courses.

use std::sync::Arc;

use backend_domain::{
    actor::Actor,
    enrollments::{enrollment::EnrolledCourse, ports::EnrollmentRepository},
    error::AppError,
};

/// Lists the courses that a learner has.
pub struct ListEnrolledCourses {
    enrollments: Arc<dyn EnrollmentRepository>,
}

impl ListEnrolledCourses {
    /// Needs the stored enrollments.
    pub fn new(enrollments: Arc<dyn EnrollmentRepository>) -> Self {
        Self { enrollments }
    }

    /// The courses with the learner's progress.
    ///
    /// # Errors
    ///
    /// Only when the database fails.
    pub async fn execute(&self, actor: &Actor) -> Result<Vec<EnrolledCourse>, AppError> {
        self.enrollments.list_active_courses(&actor.user_id).await
    }
}
