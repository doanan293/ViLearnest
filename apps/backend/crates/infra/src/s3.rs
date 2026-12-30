//! Files at Amazon S3 or a service that speaks its language, such as Tigris or R2.

use std::time::Duration;

use async_trait::async_trait;
use aws_sdk_s3::{
    Client,
    config::{
        BehaviorVersion, Credentials, Region, RequestChecksumCalculation, timeout::TimeoutConfig,
    },
    error::BoxError,
    presigning::PresigningConfig,
};
use backend_domain::{
    error::AppError,
    storage::{ports::FileStorage, upload::UploadPlan},
};
use secrecy::{ExposeSecret, SecretString};
use url::Url;

/// How long an upload may wait before it starts.
const UPLOAD_WINDOW: Duration = Duration::from_hours(1);
const TIMEOUT: Duration = Duration::from_secs(10);

/// Where the files are.
#[derive(Clone, Debug)]
pub struct Bucket {
    /// Its name.
    pub name: String,
    /// Its region.
    pub region: String,
    /// The address of a service that is not AWS.
    pub endpoint: Option<Url>,
    /// Who we are there.
    pub access_key_id: String,
    /// Proves it.
    pub secret_access_key: SecretString,
}

/// Works on one bucket.
#[derive(Clone, Debug)]
pub struct S3Storage {
    client: Client,
    bucket: String,
}

impl S3Storage {
    /// Works on `bucket`. Nothing is sent yet.
    #[must_use]
    pub fn new(bucket: Bucket) -> Self {
        let secret = bucket.secret_access_key.expose_secret();
        let credentials = Credentials::new(
            bucket.access_key_id,
            secret,
            None,
            None,
            "vilearnest settings",
        );
        let mut config = aws_sdk_s3::Config::builder()
            .behavior_version(BehaviorVersion::latest())
            .region(Region::new(bucket.region))
            .credentials_provider(credentials)
            // Other services do not know the newer checksums, and a browser cannot add them.
            .request_checksum_calculation(RequestChecksumCalculation::WhenRequired)
            .timeout_config(TimeoutConfig::builder().operation_timeout(TIMEOUT).build());
        if let Some(endpoint) = bucket.endpoint {
            config = config.endpoint_url(endpoint.as_str().trim_end_matches('/'));
        }
        Self {
            client: Client::from_conf(config.build()),
            bucket: bucket.name,
        }
    }
}

fn storage_error(error: impl Into<BoxError>) -> AppError {
    AppError::unavailable("STORAGE_UNAVAILABLE", "The file storage does not answer")
        .caused_by(error)
}

#[async_trait]
impl FileStorage for S3Storage {
    async fn sign_upload(&self, plan: &UploadPlan) -> Result<Url, AppError> {
        let window = PresigningConfig::expires_in(UPLOAD_WINDOW).map_err(AppError::internal)?;
        let size = i64::try_from(plan.size).map_err(AppError::internal)?;
        let request = self
            .client
            .put_object()
            .bucket(&self.bucket)
            .key(&plan.key)
            .content_type(plan.content_type)
            .content_length(size)
            .presigned(window)
            .await
            .map_err(AppError::internal)?;
        Url::parse(request.uri()).map_err(AppError::internal)
    }

    async fn delete(&self, key: &str) -> Result<(), AppError> {
        let request = self.client.delete_object().bucket(&self.bucket).key(key);
        request.send().await.map(drop).map_err(storage_error)
    }
}
