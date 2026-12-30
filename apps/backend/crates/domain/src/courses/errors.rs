//! Errors that several course rules share.

use crate::error::AppError;

/// No such course, or not one that this user may see.
#[must_use]
pub fn course_not_found() -> AppError {
    AppError::not_found("COURSE_NOT_FOUND", "Course not found")
}

/// No such chapter.
#[must_use]
pub fn chapter_not_found() -> AppError {
    AppError::not_found("CHAPTER_NOT_FOUND", "Chapter not found")
}

/// No such lesson.
#[must_use]
pub fn lesson_not_found() -> AppError {
    AppError::not_found("LESSON_NOT_FOUND", "Lesson not found")
}

/// Another course has this address.
#[must_use]
pub fn slug_taken() -> AppError {
    AppError::conflict("COURSE_SLUG_TAKEN", "Another course uses this slug")
}

/// Learners have the course, so it cannot go away.
#[must_use]
pub fn course_has_enrollments() -> AppError {
    AppError::conflict(
        "COURSE_HAS_ENROLLMENTS",
        "The course has enrollments, which would be lost",
    )
}
