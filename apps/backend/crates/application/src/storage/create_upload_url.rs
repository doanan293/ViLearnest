//! Lets a browser upload a file.

use std::sync::Arc;

use backend_domain::{
    actor::Actor,
    error::AppError,
    ports::{Clock, IdGenerator},
    storage::{
        ports::{FileCleaner, FileStorage, UploadLog},
        upload::{UNSAVED_KEPT_FOR, UploadInput, UploadRecord, plan_upload, too_many_uploads},
    },
};
use url::Url;

/// Hands out addresses for uploads.
pub struct CreateUploadUrl {
    files: Arc<dyn FileStorage>,
    uploads: Arc<dyn UploadLog>,
    cleaner: Arc<dyn FileCleaner>,
    ids: Arc<dyn IdGenerator>,
    clock: Arc<dyn Clock>,
}

/// Where to send a file, and where it will be.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UploadTicket {
    /// Accepts the file with `PUT`.
    pub url: Url,
    /// The name to remember.
    pub key: String,
}

impl CreateUploadUrl {
    /// Needs the storage, the list of uploads, a way to clear the storage, ids and the time.
    pub fn new(
        files: Arc<dyn FileStorage>,
        uploads: Arc<dyn UploadLog>,
        cleaner: Arc<dyn FileCleaner>,
        ids: Arc<dyn IdGenerator>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            files,
            uploads,
            cleaner,
            ids,
            clock,
        }
    }

    /// An address for exactly this file. Also clears away files that were uploaded long ago and
    /// never saved: whoever adds files pays for the cleaning.
    ///
    /// # Errors
    ///
    /// Those of `plan_upload`, and `TOO_MANY_UPLOADS` for a learner.
    pub async fn execute(
        &self,
        actor: &Actor,
        input: &UploadInput,
    ) -> Result<UploadTicket, AppError> {
        let plan = plan_upload(actor, input, &self.ids.new_id())?;
        let now = self.clock.now();
        let record = UploadRecord::new(actor, &plan.key, now);
        if !self.uploads.record(&record).await? {
            return Err(too_many_uploads());
        }
        self.cleaner.clean_unsaved(now - UNSAVED_KEPT_FOR).await;
        let url = self.files.sign_upload(&plan).await?;
        Ok(UploadTicket { url, key: plan.key })
    }
}
