//! The client for requests to other services.

use std::time::Duration;

use reqwest::{Client, redirect::Policy};

const TIMEOUT: Duration = Duration::from_secs(10);

/// Builds the client. It follows no redirects, because an answer must come from whom we asked.
///
/// # Errors
///
/// When the encryption cannot be set up.
pub fn build() -> Result<Client, reqwest::Error> {
    Client::builder()
        .redirect(Policy::none())
        .timeout(TIMEOUT)
        .user_agent("vilearnest")
        .build()
}
