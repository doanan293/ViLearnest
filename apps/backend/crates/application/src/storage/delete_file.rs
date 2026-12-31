//! Deletes a file.

use std::sync::Arc;

use backend_domain::{
    actor::Actor,
    error::AppError,
    profiles::ports::ProfileRepository,
    storage::{
        access::{file_in_use, file_not_yours, is_legacy_upload, is_own_avatar},
        ports::{FileStorage, StorageUsage},
    },
};

/// Deletes files.
pub struct DeleteFile {
    files: Arc<dyn FileStorage>,
    usage: Arc<dyn StorageUsage>,
    profiles: Arc<dyn ProfileRepository>,
}

impl DeleteFile {
    /// Needs the storage, where files are used, and the stored profiles.
    pub fn new(
        files: Arc<dyn FileStorage>,
        usage: Arc<dyn StorageUsage>,
        profiles: Arc<dyn ProfileRepository>,
    ) -> Self {
        Self {
            files,
            usage,
            profiles,
        }
    }

    /// Deletes the file. Admins may delete any that is not in use.
    ///
    /// # Errors
    ///
    /// `VALIDATION_ERROR` for an empty key, because storage could take it for the whole bucket;
    /// `FILE_NOT_YOURS`; `FILE_IN_USE`.
    pub async fn execute(&self, actor: &Actor, key: &str) -> Result<(), AppError> {
        if key.trim().is_empty() {
            return Err(AppError::invalid_input(
                "VALIDATION_ERROR",
                "Name the file to delete",
            ));
        }
        let is_allowed = actor.require_admin().is_ok()
            || is_own_avatar(key, &actor.user_id)
            || self.is_own_legacy_picture(actor, key).await?;
        if !is_allowed {
            return Err(file_not_yours());
        }
        if self.usage.is_used_by_course_or_lesson(key).await? {
            return Err(file_in_use());
        }
        self.files.delete(key).await
    }

    /// Old pictures lie in one folder with old course files, so the name alone says nothing.
    async fn is_own_legacy_picture(&self, actor: &Actor, key: &str) -> Result<bool, AppError> {
        if !is_legacy_upload(key) {
            return Ok(false);
        }
        let user = self.profiles.find(&actor.user_id).await?;
        Ok(user.is_some_and(|user| user.image.as_deref() == Some(key)))
    }
}
