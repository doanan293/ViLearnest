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

use crate::courses::CourseFiles;

/// Changes what is written about a course.
pub struct UpdateCourse {
    courses: Arc<dyn CourseReader>,
    writer: Arc<dyn CourseWriter>,
    files: CourseFiles,
}

impl UpdateCourse {
    /// Needs the stored courses, the way to change them, and their files.
    pub fn new(
        courses: Arc<dyn CourseReader>,
        writer: Arc<dyn CourseWriter>,
        files: CourseFiles,
    ) -> Self {
        Self {
            courses,
            writer,
            files,
        }
    }

    /// Replaces everything except the chapters.
    ///
    /// # Errors
    ///
    /// Those of `CreateCourse`, `COURSE_NOT_FOUND`, or `FILE_MISSING` for a picture that is gone.
    pub async fn execute(
        &self,
        actor: &Actor,
        id: &CourseId,
        draft: &CourseDraft,
    ) -> Result<CourseOutline, AppError> {
        actor.require_admin()?;
        draft.check()?;
        let before = self.courses.find(id).await?.ok_or_else(course_not_found)?;
        let (old, new) = (&before.course.details.file_key, &draft.details.file_key);
        self.files.check_replacement(Some(old), Some(new)).await?;
        self.writer.update(id, draft).await?;
        if old != new {
            self.files.clean(vec![old.clone()]).await;
        }
        self.courses.find(id).await?.ok_or_else(course_not_found)
    }
}
