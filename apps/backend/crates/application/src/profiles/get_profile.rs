//! Shows a profile.

use std::sync::Arc;

use backend_domain::{
    actor::Actor,
    error::AppError,
    ids::UserId,
    profiles::{
        ports::ProfileRepository,
        profile::{UserProfile, user_not_found},
    },
};

/// Shows profiles to their owners and to admins.
pub struct GetProfile {
    profiles: Arc<dyn ProfileRepository>,
}

impl GetProfile {
    /// Needs the stored profiles.
    pub fn new(profiles: Arc<dyn ProfileRepository>) -> Self {
        Self { profiles }
    }

    /// The profile of `id`.
    ///
    /// # Errors
    ///
    /// `ADMIN_REQUIRED` for the profile of somebody else, or `USER_NOT_FOUND`.
    pub async fn execute(&self, actor: &Actor, id: &UserId) -> Result<UserProfile, AppError> {
        actor.require_self_or_admin(id)?;
        self.profiles.find(id).await?.ok_or_else(user_not_found)
    }
}
