//! A course for editing.

use std::sync::Arc;

use backend_domain::{
    actor::Actor,
    courses::{course::CourseOutline, errors::course_not_found, ports::CourseReader},
    error::AppError,
    ids::CourseId,
};

/// Shows a course in any status.
pub struct GetAdminCourse {
    courses: Arc<dyn CourseReader>,
}

impl GetAdminCourse {
    /// Needs the stored courses.
    pub fn new(courses: Arc<dyn CourseReader>) -> Self {
        Self { courses }
    }

    /// The course in both languages.
    ///
    /// # Errors
    ///
    /// `ADMIN_REQUIRED` or `COURSE_NOT_FOUND`.
    pub async fn execute(&self, actor: &Actor, id: &CourseId) -> Result<CourseOutline, AppError> {
        actor.require_admin()?;
        self.courses.find(id).await?.ok_or_else(course_not_found)
    }
}
