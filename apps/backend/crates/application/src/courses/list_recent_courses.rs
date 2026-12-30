//! The newest work on the admin dashboard.

use std::sync::Arc;

use backend_domain::{
    actor::Actor,
    courses::{course::Course, ports::CourseReader},
    error::AppError,
};

/// What the dashboard has room for.
const SHOWN: u32 = 2;

/// Lists the courses that were changed last.
pub struct ListRecentCourses {
    courses: Arc<dyn CourseReader>,
}

impl ListRecentCourses {
    /// Needs the stored courses.
    pub fn new(courses: Arc<dyn CourseReader>) -> Self {
        Self { courses }
    }

    /// The last two.
    ///
    /// # Errors
    ///
    /// `ADMIN_REQUIRED`.
    pub async fn execute(&self, actor: &Actor) -> Result<Vec<Course>, AppError> {
        actor.require_admin()?;
        self.courses.list_recent(SHOWN).await
    }
}
