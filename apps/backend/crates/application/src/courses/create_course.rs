//! Adds a course.

use std::sync::Arc;

use backend_domain::{
    actor::Actor,
    courses::{
        course::{CourseDraft, CourseOutline, NewCourse},
        errors::course_not_found,
        ports::{CourseReader, CourseWriter},
    },
    error::AppError,
    ids::CourseId,
    ports::IdGenerator,
};

/// Creates courses.
pub struct CreateCourse {
    courses: Arc<dyn CourseReader>,
    writer: Arc<dyn CourseWriter>,
    ids: Arc<dyn IdGenerator>,
}

impl CreateCourse {
    /// Needs the stored courses, the way to change them and a source of ids.
    pub fn new(
        courses: Arc<dyn CourseReader>,
        writer: Arc<dyn CourseWriter>,
        ids: Arc<dyn IdGenerator>,
    ) -> Self {
        Self {
            courses,
            writer,
            ids,
        }
    }

    /// Creates a course without chapters.
    ///
    /// # Errors
    ///
    /// `ADMIN_REQUIRED`, `TITLE_REQUIRED`, `INVALID_COURSE` or `COURSE_SLUG_TAKEN`.
    pub async fn execute(
        &self,
        actor: &Actor,
        draft: CourseDraft,
    ) -> Result<CourseOutline, AppError> {
        actor.require_admin()?;
        draft.check()?;
        let course = NewCourse {
            id: CourseId::new(self.ids.new_id()),
            author: actor.user_id.clone(),
            draft,
        };
        self.writer.create(&course).await?;
        self.courses
            .find(&course.id)
            .await?
            .ok_or_else(course_not_found)
    }
}
