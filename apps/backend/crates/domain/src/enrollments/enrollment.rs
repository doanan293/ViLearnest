//! A learner's right to a course.

use crate::{
    courses::course::Course,
    ids::{CourseId, EnrollmentId, UserId},
};

/// How far an enrollment is.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EnrollmentStatus {
    /// Waits for a payment.
    Pending,
    /// The learner has the course.
    Active,
    /// The learner no longer has it.
    Cancelled,
}

impl EnrollmentStatus {
    /// Reads a name from the database.
    #[must_use]
    pub fn parse(name: &str) -> Option<Self> {
        match name {
            "Pending" => Some(Self::Pending),
            "Active" => Some(Self::Active),
            "Cancelled" => Some(Self::Cancelled),
            _ => None,
        }
    }
}

/// One learner and one course. There is at most one enrollment for each pair.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Enrollment {
    /// Its id.
    pub id: EnrollmentId,
    /// The learner.
    pub user_id: UserId,
    /// The course.
    pub course_id: CourseId,
    /// What it costs or did cost, in cents.
    pub amount_minor: i64,
    /// How far it is.
    pub status: EnrollmentStatus,
}

/// A course that a learner has, and how far they are.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EnrolledCourse {
    /// The course, in any status.
    pub course: Course,
    /// How many lessons it has.
    pub total_lessons: i64,
    /// How many of them the learner has finished.
    pub completed_lessons: i64,
}
