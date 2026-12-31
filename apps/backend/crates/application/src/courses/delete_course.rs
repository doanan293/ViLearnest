//! Removes a course.

use std::sync::Arc;

use backend_domain::{
    actor::Actor,
    courses::{errors::course_not_found, ports::CourseWriter},
    error::AppError,
    ids::CourseId,
};

use crate::courses::CourseFiles;

/// Deletes courses.
pub struct DeleteCourse {
    writer: Arc<dyn CourseWriter>,
    files: CourseFiles,
}

impl DeleteCourse {
    /// Needs the way to change them, and their files.
    pub fn new(writer: Arc<dyn CourseWriter>, files: CourseFiles) -> Self {
        Self { writer, files }
    }

    /// Deletes the course with everything in it.
    ///
    /// # Errors
    ///
    /// `ADMIN_REQUIRED`, `COURSE_NOT_FOUND` or `COURSE_HAS_ENROLLMENTS`.
    pub async fn execute(&self, actor: &Actor, id: &CourseId) -> Result<(), AppError> {
        actor.require_admin()?;
        let files = self.writer.delete(id).await?;
        self.files.clean(files.ok_or_else(course_not_found)?).await;
        Ok(())
    }
}
