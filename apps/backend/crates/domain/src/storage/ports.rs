//! What the file rules need from the outside.

use async_trait::async_trait;
use time::OffsetDateTime;
use url::Url;

use super::upload::{UploadPlan, UploadRecord};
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

    /// Whether the file is the picture of a user.
    async fn is_picture_of_user(&self, key: &str) -> Result<bool, AppError>;
}

/// Remembers which uploads were allowed.
#[async_trait]
pub trait UploadLog: Send + Sync {
    /// Writes the upload down. `false` when the user has none left.
    async fn record(&self, upload: &UploadRecord) -> Result<bool, AppError>;

    /// The keys of at most `count` uploads from before `moment`, the oldest first.
    async fn oldest_before(
        &self,
        moment: OffsetDateTime,
        count: i64,
    ) -> Result<Vec<String>, AppError>;

    /// Removes an upload from the list.
    async fn forget(&self, key: &str) -> Result<(), AppError>;
}

/// Clears away files after the change that no longer needs them.
#[async_trait]
pub trait FileCleaner: Send + Sync {
    /// Deletes those that no course, lesson or user shows. The change itself is already saved, so a
    /// failure is only logged.
    async fn clean(&self, keys: &[String]);

    /// Deletes some files that were uploaded before `moment` and never saved. A failure is only
    /// logged, and the file has its turn again.
    async fn clean_unsaved(&self, moment: OffsetDateTime);
}
