//! Clears away files that nobody needs any more.

use std::sync::Arc;

use async_trait::async_trait;
use backend_domain::{
    error::AppError,
    storage::ports::{FileCleaner, FileStorage, StorageUsage, UploadLog},
};
use time::OffsetDateTime;

/// How many unsaved files go at a time, because somebody waits meanwhile.
const UNSAVED_AT_ONCE: i64 = 5;

/// Deletes files after a look at the database.
#[derive(Clone)]
pub struct UnusedFileCleaner {
    files: Arc<dyn FileStorage>,
    usage: Arc<dyn StorageUsage>,
    uploads: Arc<dyn UploadLog>,
}

impl UnusedFileCleaner {
    /// Needs the storage, where files are used, and what was uploaded.
    #[must_use]
    pub fn new(
        files: Arc<dyn FileStorage>,
        usage: Arc<dyn StorageUsage>,
        uploads: Arc<dyn UploadLog>,
    ) -> Self {
        Self {
            files,
            usage,
            uploads,
        }
    }

    async fn delete_unused(&self, key: &str) -> Result<(), AppError> {
        if self.usage.is_used_by_course_or_lesson(key).await?
            || self.usage.is_picture_of_user(key).await?
        {
            return Ok(());
        }
        self.files.delete(key).await
    }

    async fn delete_unsaved(&self, moment: OffsetDateTime) -> Result<(), AppError> {
        for key in self.uploads.oldest_before(moment, UNSAVED_AT_ONCE).await? {
            self.delete_unused(&key).await?;
            self.uploads.forget(&key).await?;
        }
        Ok(())
    }
}

#[async_trait]
impl FileCleaner for UnusedFileCleaner {
    async fn clean(&self, keys: &[String]) {
        for key in keys {
            if let Err(error) = self.delete_unused(key).await {
                tracing::warn!(key, code = error.code, "a file that nobody uses stays");
            }
        }
    }

    async fn clean_unsaved(&self, moment: OffsetDateTime) {
        if let Err(error) = self.delete_unsaved(moment).await {
            tracing::warn!(code = error.code, "files that were never saved stay");
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use backend_domain::storage::upload::{UploadPlan, UploadRecord};
    use url::Url;

    use super::*;

    /// `used` is in a course, `broken` cannot be deleted.
    #[derive(Default)]
    struct Shelf(Mutex<Vec<String>>);

    #[async_trait]
    impl FileStorage for Shelf {
        async fn sign_upload(&self, _: &UploadPlan) -> Result<Url, AppError> {
            Err(AppError::internal("not needed here"))
        }

        async fn exists(&self, _: &str) -> Result<bool, AppError> {
            Ok(true)
        }

        async fn delete(&self, key: &str) -> Result<(), AppError> {
            if key == "broken" {
                return Err(AppError::internal("no answer"));
            }
            self.0.lock().unwrap().push(key.to_owned());
            Ok(())
        }
    }

    #[async_trait]
    impl StorageUsage for Shelf {
        async fn is_used_by_course_or_lesson(&self, key: &str) -> Result<bool, AppError> {
            Ok(key == "used")
        }

        async fn is_picture_of_user(&self, key: &str) -> Result<bool, AppError> {
            Ok(key == "avatar")
        }
    }

    /// The uploads that are left.
    struct Log(Mutex<Vec<String>>);

    #[async_trait]
    impl UploadLog for Log {
        async fn record(&self, _: &UploadRecord) -> Result<bool, AppError> {
            Ok(true)
        }

        async fn oldest_before(&self, _: OffsetDateTime, _: i64) -> Result<Vec<String>, AppError> {
            Ok(self.0.lock().unwrap().clone())
        }

        async fn forget(&self, key: &str) -> Result<(), AppError> {
            self.0.lock().unwrap().retain(|other| other != key);
            Ok(())
        }
    }

    fn cleaner(shelf: &Arc<Shelf>, uploads: &[&str]) -> (UnusedFileCleaner, Arc<Log>) {
        let uploads = uploads.iter().map(|&key| key.to_owned()).collect();
        let log = Arc::new(Log(Mutex::new(uploads)));
        let cleaner = UnusedFileCleaner::new(shelf.clone(), shelf.clone(), log.clone());
        (cleaner, log)
    }

    #[tokio::test]
    async fn used_files_stay_and_one_failure_does_not_stop_the_rest() {
        let shelf = Arc::new(Shelf::default());
        cleaner(&shelf, &[])
            .0
            .clean(&["used", "avatar", "broken", "old"].map(str::to_owned))
            .await;
        assert_eq!(*shelf.0.lock().unwrap(), ["old"]);
    }

    #[tokio::test]
    async fn a_file_that_cannot_be_deleted_is_tried_again_later() {
        let shelf = Arc::new(Shelf::default());
        let (cleaner, log) = cleaner(&shelf, &["used", "unsaved", "broken"]);
        cleaner.clean_unsaved(OffsetDateTime::UNIX_EPOCH).await;
        assert_eq!(*shelf.0.lock().unwrap(), ["unsaved"]);
        assert_eq!(*log.0.lock().unwrap(), ["broken"]);
    }
}
