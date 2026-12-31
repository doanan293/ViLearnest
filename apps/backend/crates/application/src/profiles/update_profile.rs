//! Edits a profile.

use std::sync::Arc;

use backend_domain::{
    actor::Actor,
    error::AppError,
    ids::UserId,
    ports::Clock,
    profiles::{
        ports::ProfileRepository,
        profile::{ProfileInput, UserProfile, user_not_found},
    },
    storage::{
        access::{check_avatar, is_own_avatar},
        ports::FileCleaner,
    },
};

/// Changes profiles, for their owners and for admins.
pub struct UpdateProfile {
    profiles: Arc<dyn ProfileRepository>,
    clock: Arc<dyn Clock>,
    cleaner: Arc<dyn FileCleaner>,
}

impl UpdateProfile {
    /// Needs the stored profiles, the time and a way to clear away old pictures.
    pub fn new(
        profiles: Arc<dyn ProfileRepository>,
        clock: Arc<dyn Clock>,
        cleaner: Arc<dyn FileCleaner>,
    ) -> Self {
        Self {
            profiles,
            clock,
            cleaner,
        }
    }

    /// Replaces the whole profile of `id`.
    ///
    /// # Errors
    ///
    /// `ADMIN_REQUIRED`, `USER_NOT_FOUND`, `INVALID_PROFILE` or `AVATAR_NOT_ALLOWED`.
    pub async fn execute(
        &self,
        actor: &Actor,
        id: &UserId,
        input: ProfileInput,
    ) -> Result<UserProfile, AppError> {
        actor.require_self_or_admin(id)?;
        let current = self.profiles.find(id).await?.ok_or_else(user_not_found)?;
        let update = input.check(current.profile.as_ref(), self.clock.now())?;
        check_avatar(update.image.as_deref(), current.image.as_deref(), id)?;
        self.profiles.update(id, &update).await?;
        let replaced = current
            .image
            .filter(|old| Some(old) != update.image.as_ref() && is_own_avatar(old, id));
        self.cleaner.clean(replaced.as_slice()).await;
        self.profiles.find(id).await?.ok_or_else(user_not_found)
    }
}
