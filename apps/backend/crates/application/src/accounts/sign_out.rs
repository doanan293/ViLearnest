//! Ends a session.

use std::sync::Arc;

use backend_domain::{
    accounts::ports::{SecretGenerator, SessionRepository},
    error::AppError,
};
use secrecy::SecretString;

/// Signs out on one device.
pub struct SignOut {
    sessions: Arc<dyn SessionRepository>,
    secrets: Arc<dyn SecretGenerator>,
}

impl SignOut {
    /// Needs the stored sessions and the way their tokens are hashed.
    pub fn new(sessions: Arc<dyn SessionRepository>, secrets: Arc<dyn SecretGenerator>) -> Self {
        Self { sessions, secrets }
    }

    /// Ends the session. An unknown token is fine: the result is the same.
    ///
    /// # Errors
    ///
    /// When the session cannot be deleted.
    pub async fn execute(&self, token: &SecretString) -> Result<(), AppError> {
        self.sessions.delete(&self.secrets.digest(token)).await
    }
}
