//! Signs in somebody who comes back from Google or GitHub.

use std::sync::Arc;

use backend_domain::{
    accounts::{
        errors::{social_email_not_verified, social_sign_in_failed},
        ports::UserRepository,
        session::NewSession,
        social::{ProviderName, SocialIdentity},
    },
    error::AppError,
    ids::UserId,
    ports::IdGenerator,
};
use secrecy::SecretString;

use crate::accounts::{SessionStarter, SocialProviders};

/// Finishes a sign-in with a provider.
pub struct FinishSocialSignIn {
    providers: SocialProviders,
    users: Arc<dyn UserRepository>,
    ids: Arc<dyn IdGenerator>,
    sessions: SessionStarter,
}

impl FinishSocialSignIn {
    /// Needs the providers, the stored users, new ids and new sessions.
    pub fn new(
        providers: SocialProviders,
        users: Arc<dyn UserRepository>,
        ids: Arc<dyn IdGenerator>,
        sessions: SessionStarter,
    ) -> Self {
        Self {
            providers,
            users,
            ids,
            sessions,
        }
    }

    /// Signs in. A new person gets an account, somebody with the same proven address a link.
    ///
    /// # Errors
    ///
    /// `SOCIAL_SIGN_IN_FAILED`, `SOCIAL_EMAIL_NOT_VERIFIED` or `USER_BANNED`.
    pub async fn execute(
        &self,
        provider: ProviderName,
        code: SecretString,
        verifier: SecretString,
    ) -> Result<NewSession, AppError> {
        let identity = self
            .providers
            .get(provider)
            .fetch_identity(code, verifier)
            .await?;
        if self.users.find_by_social(&identity).await?.is_none() {
            self.join(&identity).await?;
        }
        let user = self
            .users
            .find_by_social(&identity)
            .await?
            .ok_or_else(social_sign_in_failed)?;
        self.sessions.start(&user).await
    }

    async fn join(&self, identity: &SocialIdentity) -> Result<(), AppError> {
        let email = identity
            .verified_email
            .as_ref()
            .ok_or_else(social_email_not_verified)?;
        let id = UserId::new(self.ids.new_id());
        if self.users.create_with_social(&id, email, identity).await? {
            return Ok(());
        }
        let user = self
            .users
            .find_by_email(email)
            .await?
            .ok_or_else(social_sign_in_failed)?;
        self.users.link_social(&user.id, identity).await
    }
}
