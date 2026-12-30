//! What the import rules need from the outside.

use async_trait::async_trait;

use super::{
    course::{ImportPlan, MediaFile, PreparedCourse},
    translations::{TextChange, TextRow},
};
use crate::{error::AppError, ids::UserId};

/// Reads prepared courses.
pub trait CourseSource: Send + Sync {
    /// Reads the course with this name.
    ///
    /// # Errors
    ///
    /// When it is missing or has the wrong form.
    fn read(&self, name: &str) -> Result<PreparedCourse, AppError>;
}

/// Writes imported courses.
#[async_trait]
pub trait CourseImporter: Send + Sync {
    /// The user with this address.
    async fn find_author(&self, email: &str) -> Result<Option<UserId>, AppError>;

    /// Fails with `COURSE_HAS_ENROLLMENTS` when the course exists and somebody has it.
    async fn check_replaceable(&self, slug: &str) -> Result<(), AppError>;

    /// Adds the course, in place of the one with the same slug. Checks like `check_replaceable`
    /// again, and changes everything or nothing.
    async fn replace(&self, author: &UserId, plan: &ImportPlan) -> Result<(), AppError>;
}

/// Uploads files of imported courses.
#[async_trait]
pub trait MediaStore: Send + Sync {
    /// Uploads a file, unless one with the same key and size is there.
    async fn upload(&self, file: &MediaFile) -> Result<(), AppError>;
}

/// Reads and writes the texts of courses, chapters and lessons.
#[async_trait]
pub trait TranslationStore: Send + Sync {
    /// All texts of a course, or `None` when it does not exist.
    async fn load(&self, slug: &str) -> Result<Option<Vec<TextRow>>, AppError>;

    /// Writes all changes or none. A text that is no longer what the change expects is left alone;
    /// those changes are returned.
    async fn apply(&self, changes: &[TextChange]) -> Result<Vec<TextChange>, AppError>;
}
