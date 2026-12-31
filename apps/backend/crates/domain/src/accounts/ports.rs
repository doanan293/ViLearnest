//! What the account rules need from the outside.

use async_trait::async_trait;
use secrecy::SecretString;
use time::OffsetDateTime;
use url::Url;

use crate::{
    accounts::{
        code::{CodePurpose, EmailMessage, StoredCode},
        email::Email,
        password::Password,
        session::Session,
        social::SocialIdentity,
        user::User,
    },
    error::AppError,
    ids::UserId,
};

/// A user together with the stored password, if they have one.
#[derive(Clone, Debug)]
pub struct Credentials {
    /// The user.
    pub user: User,
    /// Absent for people who only use Google or GitHub.
    pub password_hash: Option<String>,
}

/// Somebody who signs up with a password.
#[derive(Clone, Debug)]
pub struct NewUser {
    /// Id of the new row.
    pub id: UserId,
    /// The name others will see.
    pub name: String,
    /// The address, not proven yet.
    pub email: Email,
    /// The hashed password.
    pub password_hash: String,
}

/// Stores users and their ways to sign in.
#[async_trait]
pub trait UserRepository: Send + Sync {
    /// Finds a user by address.
    async fn find_by_email(&self, email: &Email) -> Result<Option<User>, AppError>;

    /// Finds a user by address, with the stored password.
    async fn find_credentials(&self, email: &Email) -> Result<Option<Credentials>, AppError>;

    /// Adds a user. Returns `false` and changes nothing when the address is taken.
    async fn create_with_password(&self, user: &NewUser) -> Result<bool, AppError>;

    /// Finds the user that an account at a provider belongs to.
    async fn find_by_social(&self, identity: &SocialIdentity) -> Result<Option<User>, AppError>;

    /// Adds a user who comes from a provider, with a proven address. Returns `false` and changes
    /// nothing when the address is taken.
    async fn create_with_social(
        &self,
        id: &UserId,
        email: &Email,
        identity: &SocialIdentity,
    ) -> Result<bool, AppError>;

    /// Links an account at a provider to a user with the same proven address. When the user never
    /// proved it, the same is removed as in `claim`.
    async fn link_social(&self, id: &UserId, identity: &SocialIdentity) -> Result<(), AppError>;

    /// Records that the address was proven. Everything else stays.
    async fn mark_email_verified(&self, id: &UserId) -> Result<(), AppError>;

    /// Records that the address was proven by somebody who may not be the one who signed up. When it
    /// was not proven before, the password, the links and the sessions are removed.
    async fn claim(&self, id: &UserId) -> Result<(), AppError>;

    /// Sets a password after the address was proven and ends every session. When the address was not
    /// proven before, links to other accounts are removed.
    async fn reset_password(&self, id: &UserId, password_hash: &str) -> Result<(), AppError>;
}

/// Stores one code per address and purpose.
#[async_trait]
pub trait CodeRepository: Send + Sync {
    /// Stores a code in place of the earlier one. Returns `false` and changes nothing when that one
    /// is younger than `RESEND_WAIT`, or the address got `MAX_CODES` lately.
    async fn save(
        &self,
        email: &Email,
        purpose: CodePurpose,
        code: &StoredCode,
    ) -> Result<bool, AppError>;

    /// Counts one try and returns the code, or nothing when there is none or no try is left.
    async fn take_attempt(
        &self,
        email: &Email,
        purpose: CodePurpose,
    ) -> Result<Option<StoredCode>, AppError>;

    /// Removes the code. Only one caller gets `true`.
    async fn consume(
        &self,
        email: &Email,
        purpose: CodePurpose,
        code_hash: &str,
    ) -> Result<bool, AppError>;
}

/// Stores sessions by the hash of their token.
#[async_trait]
pub trait SessionRepository: Send + Sync {
    /// Adds a session.
    async fn create(&self, session: &Session) -> Result<(), AppError>;

    /// Finds a session and its user, also when it has ended.
    async fn find(&self, id_hash: &str) -> Result<Option<(Session, User)>, AppError>;

    /// Moves the end of a session.
    async fn extend(&self, id_hash: &str, expires_at: OffsetDateTime) -> Result<(), AppError>;

    /// Ends a session. It is no error when it does not exist.
    async fn delete(&self, id_hash: &str) -> Result<(), AppError>;
}

/// Turns passwords into something safe to store.
#[async_trait]
pub trait PasswordHasher: Send + Sync {
    /// Hashes a password with a new salt.
    async fn hash(&self, password: &Password) -> Result<String, AppError>;

    /// Whether `password` is the one behind `hash`.
    async fn verify(&self, password: &Password, hash: &str) -> Result<bool, AppError>;
}

/// Makes secrets that nobody can guess.
pub trait SecretGenerator: Send + Sync {
    /// A code of six digits.
    fn new_code(&self) -> SecretString;

    /// A long token for a session.
    fn new_token(&self) -> SecretString;

    /// The form in which a code or token is stored.
    fn digest(&self, secret: &SecretString) -> String;
}

/// Lets a provider sign somebody in.
#[async_trait]
pub trait SocialProvider: Send + Sync {
    /// Where the browser must go. `state` comes back with the answer, `verifier` must be shown again
    /// in `fetch_identity`.
    fn authorize_url(&self, state: &SecretString, verifier: &SecretString) -> Url;

    /// Exchanges the code that came back for the identity of the person.
    async fn fetch_identity(
        &self,
        code: SecretString,
        verifier: SecretString,
    ) -> Result<SocialIdentity, AppError>;
}

/// Sends mail.
#[async_trait]
pub trait EmailSender: Send + Sync {
    /// Sends one mail and waits until the mail server took it.
    async fn send(&self, to: &Email, message: &EmailMessage) -> Result<(), AppError>;
}
