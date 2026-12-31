//! What the file rules need from the outside.

use async_trait::async_trait;
use url::Url;

use super::upload::UploadPlan;
use crate::error::AppError;

/// Keeps files.
#[async_trait]
pub trait FileStorage: Send + Sync {
    /// An address to which the browser can send exactly the planned file, for a limited time.
    async fn sign_upload(&self, plan: &UploadPlan) -> Result<Url, AppError>;

    /// Whether the file is there.
    async fn exists(&self, key: &str) -> Result<bool, AppError>;

    /// Removes a file. A missing one is fine.
    async fn delete(&self, key: &str) -> Result<(), AppError>;
}

/// Knows where files are used.
#[async_trait]
pub trait StorageUsage: Send + Sync {
    /// Whether a course or lesson shows the file.
    async fn is_used_by_course_or_lesson(&self, key: &str) -> Result<bool, AppError>;
}

/// Clears away files after the change that no longer needs them.
#[async_trait]
pub trait FileCleaner: Send + Sync {
    /// Deletes those that no course or lesson shows. The change itself is already saved, so a
    /// failure is only logged.
    async fn clean(&self, keys: &[String]);
}
