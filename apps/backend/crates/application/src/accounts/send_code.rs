//! Sends a one-time code by email.

use std::sync::Arc;

use backend_domain::{
    accounts::{
        code::{CodePurpose, EmailMessage, StoredCode},
        email::Email,
        ports::{CodeRepository, EmailSender, SecretGenerator, UserRepository},
    },
    error::AppError,
    ports::Clock,
};

/// Sends a code to a user.
pub struct SendCode {
    users: Arc<dyn UserRepository>,
    codes: Arc<dyn CodeRepository>,
    secrets: Arc<dyn SecretGenerator>,
    sender: Arc<dyn EmailSender>,
    clock: Arc<dyn Clock>,
}

impl SendCode {
    /// Needs the stored users and codes, new codes, mail and the time.
    pub fn new(
        users: Arc<dyn UserRepository>,
        codes: Arc<dyn CodeRepository>,
        secrets: Arc<dyn SecretGenerator>,
        sender: Arc<dyn EmailSender>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            users,
            codes,
            secrets,
            sender,
            clock,
        }
    }

    /// Sends a new code, which replaces the earlier one. An unknown address gets the same answer,
    /// but no mail.
    ///
    /// # Errors
    ///
    /// When the text is not an email address or the mail server does not answer.
    pub async fn execute(&self, email: &str, purpose: CodePurpose) -> Result<(), AppError> {
        let email = Email::parse(email)?;
        if self.users.find_by_email(&email).await?.is_none() {
            return Ok(());
        }
        let code = self.secrets.new_code();
        let stored = StoredCode {
            code_hash: self.secrets.digest(&code),
            expires_at: StoredCode::end_from(self.clock.now()),
        };
        self.codes.save(&email, purpose, &stored).await?;
        self.sender
            .send(&email, &EmailMessage::with_code(purpose, &code))
            .await
    }
}
