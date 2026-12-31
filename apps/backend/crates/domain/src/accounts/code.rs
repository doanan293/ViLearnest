//! One-time codes sent by email.

use secrecy::{ExposeSecret, SecretString};
use time::{Duration, OffsetDateTime};

/// How often a code may be tried, right or wrong.
pub const MAX_ATTEMPTS: i32 = 3;
/// How long an address waits for its next code. It limits the mail that others can cause, and the
/// guesses, because each code brings new attempts.
pub const RESEND_WAIT: Duration = Duration::minutes(1);
/// How many codes an address gets in `COUNTED_FOR`, for each purpose. Otherwise somebody with many
/// computers could guess all day.
pub const MAX_CODES: i32 = 10;
/// See `MAX_CODES`.
pub const COUNTED_FOR: Duration = Duration::days(1);
const LIFETIME: Duration = Duration::minutes(5);
const CODE_HTML: &str = include_str!("code-email.html");

/// What a code is good for. A code for one purpose fails for another.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum CodePurpose {
    /// Proves that an address belongs to the user.
    VerifyEmail,
    /// Replaces the password once.
    SignIn,
    /// Allows a new password.
    ResetPassword,
}

impl CodePurpose {
    /// The name in the database.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::VerifyEmail => "verify-email",
            Self::SignIn => "sign-in",
            Self::ResetPassword => "reset-password",
        }
    }
}

/// A code as it is stored.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StoredCode {
    /// Hash of the code.
    pub code_hash: String,
    /// When it stops working.
    pub expires_at: OffsetDateTime,
}

impl StoredCode {
    /// The end of a code that is sent at `now`.
    #[must_use]
    pub fn end_from(now: OffsetDateTime) -> OffsetDateTime {
        now + LIFETIME
    }

    /// When it was sent.
    #[must_use]
    pub fn sent_at(&self) -> OffsetDateTime {
        self.expires_at - LIFETIME
    }

    /// Whether the code with `code_hash` opens this one at `now`.
    #[must_use]
    pub fn accepts(&self, code_hash: &str, now: OffsetDateTime) -> bool {
        self.expires_at > now && self.code_hash == code_hash
    }
}

/// A mail, ready to send.
#[derive(Clone, Debug)]
pub struct EmailMessage {
    /// The subject line.
    pub subject: &'static str,
    /// The text for mail programs that show no HTML. Secret, because it holds the code.
    pub text: SecretString,
    /// The formatted text. Secret for the same reason.
    pub html: SecretString,
}

impl EmailMessage {
    /// The mail that brings a code.
    #[must_use]
    pub fn with_code(purpose: CodePurpose, code: &SecretString) -> Self {
        let (subject, heading, body) = match purpose {
            CodePurpose::ResetPassword => (
                "Reset your password - ViLearnest",
                "Reset your password",
                "Please use the following verification code to reset your password:",
            ),
            CodePurpose::VerifyEmail | CodePurpose::SignIn => (
                "Verification Code - ViLearnest",
                "Verify your email address",
                "Please use the following verification code to verify your email address and activate your account:",
            ),
        };
        let code = code.expose_secret();
        let html = CODE_HTML
            .replace("{heading}", heading)
            .replace("{body}", body)
            .replace("{code}", code);
        Self {
            subject,
            text: format!("Your verification code is: {code}").into(),
            html: html.into(),
        }
    }
}
