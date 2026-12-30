//! The page of one course.

use std::sync::Arc;

use backend_domain::{
    courses::{
        course::{CourseOutline, CourseStatus},
        errors::course_not_found,
        ports::CourseReader,
    },
    error::AppError,
};

/// Shows a published course.
pub struct GetCourse {
    courses: Arc<dyn CourseReader>,
}

impl GetCourse {
    /// Needs the stored courses.
    pub fn new(courses: Arc<dyn CourseReader>) -> Self {
        Self { courses }
    }

    /// The course with the titles of its chapters and lessons.
    ///
    /// # Errors
    ///
    /// `COURSE_NOT_FOUND`, also for drafts and archived courses.
    pub async fn execute(&self, slug: &str) -> Result<CourseOutline, AppError> {
        self.courses
            .find_by_slug(slug)
            .await?
            .filter(|outline| outline.course.details.status == CourseStatus::Published)
            .ok_or_else(course_not_found)
    }
}
