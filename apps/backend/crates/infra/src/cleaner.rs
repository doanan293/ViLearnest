//! Clears away files that nobody needs any more.

use std::sync::Arc;

use async_trait::async_trait;
use backend_domain::{
    error::AppError,
    storage::ports::{FileCleaner, FileStorage, StorageUsage},
};

/// Deletes files after a look at the database.
#[derive(Clone)]
pub struct UnusedFileCleaner {
    files: Arc<dyn FileStorage>,
    usage: Arc<dyn StorageUsage>,
}

impl UnusedFileCleaner {
    /// Needs the storage, and where files are used.
    #[must_use]
    pub fn new(files: Arc<dyn FileStorage>, usage: Arc<dyn StorageUsage>) -> Self {
        Self { files, usage }
    }

    async fn delete_unused(&self, key: &str) -> Result<(), AppError> {
        if self.usage.is_used_by_course_or_lesson(key).await? {
            return Ok(());
        }
        self.files.delete(key).await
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
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use backend_domain::storage::upload::UploadPlan;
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
    }

    #[tokio::test]
    async fn used_files_stay_and_one_failure_does_not_stop_the_rest() {
        let shelf = Arc::new(Shelf::default());
        let cleaner = UnusedFileCleaner::new(shelf.clone(), shelf.clone());
        cleaner
            .clean(&["used", "broken", "old"].map(str::to_owned))
            .await;
        assert_eq!(*shelf.0.lock().unwrap(), ["old"]);
    }
}
