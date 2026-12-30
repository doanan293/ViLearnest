//! Moves chapters.

use std::sync::Arc;

use backend_domain::{
    actor::Actor,
    courses::{errors::course_not_found, ordering::OrderItem, ports::CourseWriter},
    error::AppError,
    ids::CourseId,
};

/// Changes the order of the chapters in a course.
pub struct ReorderChapters {
    writer: Arc<dyn CourseWriter>,
}

impl ReorderChapters {
    /// Needs the way to change them.
    pub fn new(writer: Arc<dyn CourseWriter>) -> Self {
        Self { writer }
    }

    /// Moves the named chapters, all or none.
    ///
    /// # Errors
    ///
    /// `ADMIN_REQUIRED`, `COURSE_NOT_FOUND` or `INVALID_ORDER`.
    pub async fn execute(
        &self,
        actor: &Actor,
        course: &CourseId,
        items: &[OrderItem],
    ) -> Result<(), AppError> {
        actor.require_admin()?;
        if self.writer.reorder_chapters(course, items).await? {
            Ok(())
        } else {
            Err(course_not_found())
        }
    }
}
