//! Edits a course.

use std::sync::Arc;

use backend_domain::{
    actor::Actor,
    courses::{
        course::{CourseDraft, CourseOutline},
        errors::course_not_found,
        ports::{CourseReader, CourseWriter},
    },
    error::AppError,
    ids::CourseId,
};

/// Changes what is written about a course.
pub struct UpdateCourse {
    courses: Arc<dyn CourseReader>,
    writer: Arc<dyn CourseWriter>,
}

impl UpdateCourse {
    /// Needs the stored courses and the way to change them.
    pub fn new(courses: Arc<dyn CourseReader>, writer: Arc<dyn CourseWriter>) -> Self {
        Self { courses, writer }
    }

    /// Replaces everything except the chapters.
    ///
    /// # Errors
    ///
    /// Those of `CreateCourse`, or `COURSE_NOT_FOUND`.
    pub async fn execute(
        &self,
        actor: &Actor,
        id: &CourseId,
        draft: &CourseDraft,
    ) -> Result<CourseOutline, AppError> {
        actor.require_admin()?;
        draft.check()?;
        self.writer.update(id, draft).await?;
        self.courses.find(id).await?.ok_or_else(course_not_found)
    }
}
