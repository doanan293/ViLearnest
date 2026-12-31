//! The table of contents beside a lesson.

use std::{collections::HashSet, sync::Arc};

use backend_domain::{
    actor::Actor,
    courses::{course::CourseOutline, errors::course_not_found, ports::CourseReader},
    error::AppError,
    ids::LessonId,
    learning::{
        access::require_access,
        ports::{EnrollmentReader, ProgressRepository},
    },
};

/// Shows a learner their course and how far they are.
pub struct GetLearnerCourse {
    courses: Arc<dyn CourseReader>,
    enrollments: Arc<dyn EnrollmentReader>,
    progress: Arc<dyn ProgressRepository>,
}

/// A course and what the learner did in it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LearnerCourse {
    /// The course.
    pub outline: CourseOutline,
    /// The lessons that the learner has finished, in this and other courses.
    pub completed: HashSet<LessonId>,
}

impl GetLearnerCourse {
    /// Needs the stored courses, who has which course, and the finished lessons.
    pub fn new(
        courses: Arc<dyn CourseReader>,
        enrollments: Arc<dyn EnrollmentReader>,
        progress: Arc<dyn ProgressRepository>,
    ) -> Self {
        Self {
            courses,
            enrollments,
            progress,
        }
    }

    /// The course in any status, as long as the learner has it or is an admin.
    ///
    /// # Errors
    ///
    /// `COURSE_NOT_FOUND` or `NOT_ENROLLED`.
    pub async fn execute(&self, actor: &Actor, slug: &str) -> Result<LearnerCourse, AppError> {
        let user = &actor.user_id;
        let outline = self
            .courses
            .find_by_slug(slug)
            .await?
            .ok_or_else(course_not_found)?;
        let is_enrolled = self.enrollments.is_active(user, &outline.course.id).await?;
        require_access(actor, is_enrolled)?;
        let completed = self.progress.completed(user).await?;
        Ok(LearnerCourse { outline, completed })
    }
}
