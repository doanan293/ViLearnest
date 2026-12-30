//! Creates an account with a password.

use std::sync::Arc;

use backend_domain::{
    accounts::{
        email::Email,
        password::Password,
        ports::{NewUser, PasswordHasher, UserRepository},
        user::parse_name,
    },
    error::AppError,
    ids::UserId,
    ports::IdGenerator,
};
use secrecy::SecretString;

/// Creates an account. The address must be verified before the first sign-in.
pub struct SignUp {
    users: Arc<dyn UserRepository>,
    hasher: Arc<dyn PasswordHasher>,
    ids: Arc<dyn IdGenerator>,
}

impl SignUp {
    /// Needs the stored users, password hashing and new ids.
    pub fn new(
        users: Arc<dyn UserRepository>,
        hasher: Arc<dyn PasswordHasher>,
        ids: Arc<dyn IdGenerator>,
    ) -> Self {
        Self { users, hasher, ids }
    }

    /// Creates the account. A taken address gets the same answer after the same time, and the
    /// existing account stays as it is.
    ///
    /// # Errors
    ///
    /// When the name, the email or the password is not acceptable.
    pub async fn execute(
        &self,
        name: &str,
        email: &str,
        password: SecretString,
    ) -> Result<(), AppError> {
        let name = parse_name(name)?;
        let email = Email::parse(email)?;
        let password_hash = self.hasher.hash(&Password::parse(password)?).await?;
        let id = UserId::new(self.ids.new_id());
        self.users
            .create_with_password(&NewUser {
                id,
                name,
                email,
                password_hash,
            })
            .await?;
        Ok(())
    }
}
