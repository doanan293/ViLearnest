//! The course list of admins.

use std::sync::Arc;

use backend_domain::{
    actor::Actor,
    courses::{course::Course, ports::CourseReader},
    error::AppError,
};

/// Lists courses in every status.
pub struct ListAdminCourses {
    courses: Arc<dyn CourseReader>,
}

impl ListAdminCourses {
    /// Needs the stored courses.
    pub fn new(courses: Arc<dyn CourseReader>) -> Self {
        Self { courses }
    }

    /// All courses, newest first.
    ///
    /// # Errors
    ///
    /// `ADMIN_REQUIRED`.
    pub async fn execute(&self, actor: &Actor) -> Result<Vec<Course>, AppError> {
        actor.require_admin()?;
        self.courses.list_all().await
    }
}
