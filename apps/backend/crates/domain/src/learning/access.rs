//! Who may open the lessons of a course.

use crate::{
    actor::{Actor, Role},
    error::AppError,
};

/// Lets learners with an active enrollment through, and admins into every course. The status of the course does not matter:
/// who has a course keeps it when it is archived.
///
/// # Errors
///
/// `NOT_ENROLLED` for everyone else.
pub fn require_access(actor: &Actor, is_enrolled: bool) -> Result<(), AppError> {
    if is_enrolled || actor.role == Role::Admin {
        Ok(())
    } else {
        Err(AppError::forbidden(
            "NOT_ENROLLED",
            "Enroll in this course first",
        ))
    }
}
