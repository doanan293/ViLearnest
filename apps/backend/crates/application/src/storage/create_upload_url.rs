//! Lets a browser upload a file.

use std::sync::Arc;

use backend_domain::{
    actor::Actor,
    error::AppError,
    ports::IdGenerator,
    storage::{
        ports::FileStorage,
        upload::{UploadInput, plan_upload},
    },
};
use url::Url;

/// Hands out addresses for uploads.
pub struct CreateUploadUrl {
    files: Arc<dyn FileStorage>,
    ids: Arc<dyn IdGenerator>,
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
    /// Needs the storage and a source of ids.
    pub fn new(files: Arc<dyn FileStorage>, ids: Arc<dyn IdGenerator>) -> Self {
        Self { files, ids }
    }

    /// An address for exactly this file.
    ///
    /// # Errors
    ///
    /// Those of `plan_upload`.
    pub async fn execute(
        &self,
        actor: &Actor,
        input: &UploadInput,
    ) -> Result<UploadTicket, AppError> {
        let plan = plan_upload(actor, input, &self.ids.new_id())?;
        let url = self.files.sign_upload(&plan).await?;
        Ok(UploadTicket { url, key: plan.key })
    }
}
