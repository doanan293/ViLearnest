//! What the profile rules need from the outside.

use async_trait::async_trait;

use super::profile::{ProfileUpdate, UserProfile};
use crate::{error::AppError, ids::UserId};

/// Keeps profiles.
#[async_trait]
pub trait ProfileRepository: Send + Sync {
    /// All users, newest first.
    async fn list(&self) -> Result<Vec<UserProfile>, AppError>;

    /// One user.
    async fn find(&self, id: &UserId) -> Result<Option<UserProfile>, AppError>;

    /// Replaces name, picture and profile. `false` means that there is no such user.
    async fn update(&self, id: &UserId, update: &ProfileUpdate) -> Result<bool, AppError>;
}
