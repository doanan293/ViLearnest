//! Moves lessons.

use std::sync::Arc;

use backend_domain::{
    actor::Actor,
    courses::{errors::chapter_not_found, ordering::OrderItem, ports::CourseWriter},
    error::AppError,
    ids::ChapterId,
};

/// Changes the order of the lessons in a chapter.
pub struct ReorderLessons {
    writer: Arc<dyn CourseWriter>,
}

impl ReorderLessons {
    /// Needs the way to change them.
    pub fn new(writer: Arc<dyn CourseWriter>) -> Self {
        Self { writer }
    }

    /// Moves the named lessons, all or none.
    ///
    /// # Errors
    ///
    /// `ADMIN_REQUIRED`, `CHAPTER_NOT_FOUND` or `INVALID_ORDER`.
    pub async fn execute(
        &self,
        actor: &Actor,
        chapter: &ChapterId,
        items: &[OrderItem],
    ) -> Result<(), AppError> {
        actor.require_admin()?;
        if self.writer.reorder_lessons(chapter, items).await? {
            Ok(())
        } else {
            Err(chapter_not_found())
        }
    }
}
