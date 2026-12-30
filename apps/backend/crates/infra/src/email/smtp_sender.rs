//! Mail through an SMTP server.

use std::error::Error;

use async_trait::async_trait;
use backend_domain::{
    accounts::{code::EmailMessage, email::Email, ports::EmailSender},
    error::AppError,
};
use lettre::{
    Address, AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor,
    address::AddressError,
    message::{Mailbox, MultiPart},
    transport::smtp::authentication::Credentials,
};
use secrecy::{ExposeSecret, SecretString};

const RESEND_HOST: &str = "smtp.resend.com";
const RESEND_USER: &str = "resend";

/// A connection to a mail server.
pub type SmtpTransport = AsyncSmtpTransport<Tokio1Executor>;

/// Sends mail from one address.
#[derive(Clone, Debug)]
pub struct SmtpSender {
    transport: SmtpTransport,
    from: Mailbox,
}

impl SmtpSender {
    /// Uses `transport` and shows `from` as the sender, such as `ViLearnest <hello@example.com>`.
    ///
    /// # Errors
    ///
    /// When `from` is not a mail address.
    pub fn new(transport: SmtpTransport, from: &str) -> Result<Self, AppError> {
        Ok(Self {
            transport,
            from: from.parse().map_err(AppError::internal)?,
        })
    }

    fn compose(&self, to: &Email, message: &EmailMessage) -> Result<Message, AppError> {
        let to: Address = to.as_str().parse().map_err(|error: AddressError| {
            AppError::invalid_input("INVALID_EMAIL", "This is not an email address")
                .caused_by(error)
        })?;
        let body = MultiPart::alternative_plain_html(
            message.text.expose_secret().to_owned(),
            message.html.expose_secret().to_owned(),
        );
        Message::builder()
            .from(self.from.clone())
            .to(to.into())
            .subject(message.subject)
            .multipart(body)
            .map_err(AppError::internal)
    }
}

/// The connection to Resend's mail server.
///
/// # Errors
///
/// When the encryption cannot be set up.
pub fn resend(api_key: &SecretString) -> Result<SmtpTransport, Box<dyn Error + Send + Sync>> {
    let login = Credentials::new(RESEND_USER.to_owned(), api_key.expose_secret().to_owned());
    Ok(SmtpTransport::relay(RESEND_HOST)?
        .credentials(login)
        .build())
}

#[async_trait]
impl EmailSender for SmtpSender {
    async fn send(&self, to: &Email, message: &EmailMessage) -> Result<(), AppError> {
        if to.is_example() {
            tracing::info!(subject = message.subject, "mail to example.com is not sent");
            return Ok(());
        }
        let mail = self.compose(to, message)?;
        self.transport.send(mail).await.map(drop).map_err(|error| {
            AppError::unavailable("EMAIL_NOT_SENT", "The email could not be sent").caused_by(error)
        })
    }
}
