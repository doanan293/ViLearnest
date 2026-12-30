//! Sends somebody to Google or GitHub.

use std::sync::Arc;

use backend_domain::{
    accounts::{origin::TrustedOrigins, ports::SecretGenerator, social::ProviderName},
    error::AppError,
};
use secrecy::SecretString;
use url::Url;

use crate::accounts::SocialProviders;

/// What the browser must keep until it comes back.
#[derive(Clone, Debug)]
pub struct StartedSignIn {
    /// Where to send the browser.
    pub authorize_url: Url,
    /// Must come back unchanged.
    pub state: SecretString,
    /// Proves at the end that the same browser started.
    pub verifier: SecretString,
    /// Where to go afterwards.
    pub return_to: Url,
    /// Where to go when it does not work.
    pub error_return_to: Url,
}

/// Starts a sign-in with a provider.
pub struct StartSocialSignIn {
    providers: SocialProviders,
    secrets: Arc<dyn SecretGenerator>,
    origins: TrustedOrigins,
}

impl StartSocialSignIn {
    /// Needs the providers, new secrets and the addresses that are ours.
    pub fn new(
        providers: SocialProviders,
        secrets: Arc<dyn SecretGenerator>,
        origins: TrustedOrigins,
    ) -> Self {
        Self {
            providers,
            secrets,
            origins,
        }
    }

    /// Prepares the way to the provider and back.
    ///
    /// # Errors
    ///
    /// `INVALID_RETURN_ADDRESS` when an address leads to somebody else's site.
    pub fn execute(
        &self,
        provider: ProviderName,
        return_to: &str,
        error_return_to: &str,
    ) -> Result<StartedSignIn, AppError> {
        let state = self.secrets.new_token();
        let verifier = self.secrets.new_token();
        Ok(StartedSignIn {
            authorize_url: self
                .providers
                .get(provider)
                .authorize_url(&state, &verifier),
            state,
            verifier,
            return_to: self.accept(return_to)?,
            error_return_to: self.accept(error_return_to)?,
        })
    }

    fn accept(&self, address: &str) -> Result<Url, AppError> {
        self.origins.accept(address).ok_or_else(|| {
            AppError::invalid_input("INVALID_RETURN_ADDRESS", "The return address is not ours")
        })
    }
}
