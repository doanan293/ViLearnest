//! The user list of admins.

use std::sync::Arc;

use backend_domain::{
    actor::Actor,
    error::AppError,
    profiles::{ports::ProfileRepository, profile::UserProfile},
};

/// Lists all users.
pub struct ListUsers {
    profiles: Arc<dyn ProfileRepository>,
}

impl ListUsers {
    /// Needs the stored profiles.
    pub fn new(profiles: Arc<dyn ProfileRepository>) -> Self {
        Self { profiles }
    }

    /// All users, newest first.
    ///
    /// # Errors
    ///
    /// `ADMIN_REQUIRED`.
    pub async fn execute(&self, actor: &Actor) -> Result<Vec<UserProfile>, AppError> {
        actor.require_admin()?;
        self.profiles.list().await
    }
}
