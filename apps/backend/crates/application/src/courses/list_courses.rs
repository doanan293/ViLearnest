//! The catalogue.

use std::sync::Arc;

use backend_domain::{
    courses::{course::Course, ports::CourseReader},
    error::AppError,
};

/// Lists the courses that everybody can see.
pub struct ListCourses {
    courses: Arc<dyn CourseReader>,
}

impl ListCourses {
    /// Needs the stored courses.
    pub fn new(courses: Arc<dyn CourseReader>) -> Self {
        Self { courses }
    }

    /// Published courses, newest first.
    ///
    /// # Errors
    ///
    /// Only when the database fails.
    pub async fn execute(&self) -> Result<Vec<Course>, AppError> {
        self.courses.list_published().await
    }
}
