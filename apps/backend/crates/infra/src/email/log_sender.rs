//! Mail for work without a mail server.

use async_trait::async_trait;
use backend_domain::{
    accounts::{code::EmailMessage, email::Email, ports::EmailSender},
    error::AppError,
};
use secrecy::ExposeSecret;

/// Writes each mail, code included, to the log. Only for development.
#[derive(Clone, Copy, Debug)]
pub struct LogSender;

#[async_trait]
impl EmailSender for LogSender {
    async fn send(&self, to: &Email, message: &EmailMessage) -> Result<(), AppError> {
        tracing::info!(%to, subject = message.subject, "{}", message.text.expose_secret());
        Ok(())
    }
}
