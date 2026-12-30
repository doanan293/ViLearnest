//! Who may open the lessons of a course.

use crate::error::AppError;

/// Lets only learners with an active enrollment through. The status of the course does not matter:
/// who has a course keeps it when it is archived.
///
/// # Errors
///
/// `NOT_ENROLLED` for everyone else, admins included.
pub fn require_enrollment(is_enrolled: bool) -> Result<(), AppError> {
    if is_enrolled {
        Ok(())
    } else {
        Err(AppError::forbidden(
            "NOT_ENROLLED",
            "Enroll in this course first",
        ))
    }
}
