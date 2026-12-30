//! Removes a course.

use std::sync::Arc;

use backend_domain::{
    actor::Actor,
    courses::{errors::course_not_found, ports::CourseWriter},
    error::AppError,
    ids::CourseId,
};

/// Deletes courses.
pub struct DeleteCourse {
    writer: Arc<dyn CourseWriter>,
}

impl DeleteCourse {
    /// Needs the way to change them.
    pub fn new(writer: Arc<dyn CourseWriter>) -> Self {
        Self { writer }
    }

    /// Deletes the course with everything in it.
    ///
    /// # Errors
    ///
    /// `ADMIN_REQUIRED`, `COURSE_NOT_FOUND` or `COURSE_HAS_ENROLLMENTS`.
    pub async fn execute(&self, actor: &Actor, id: &CourseId) -> Result<(), AppError> {
        actor.require_admin()?;
        if self.writer.delete(id).await? {
            Ok(())
        } else {
            Err(course_not_found())
        }
    }
}
