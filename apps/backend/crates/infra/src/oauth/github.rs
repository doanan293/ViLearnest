//! GitHub.

use async_trait::async_trait;
use backend_domain::{
    accounts::{
        email::Email,
        ports::SocialProvider,
        social::{ProviderName, SocialIdentity},
    },
    error::AppError,
};
use reqwest::Client;
use secrecy::SecretString;
use serde::Deserialize;
use url::Url;

use super::{Endpoints, Flow, OAuthApp};

const SCOPES: &[&str] = &["read:user", "user:email"];

/// Signs people in with GitHub.
#[derive(Clone, Debug)]
pub struct GitHub {
    flow: Flow,
    identity: Url,
}

#[derive(Deserialize)]
struct Profile {
    id: u64,
    login: String,
    name: Option<String>,
    avatar_url: Option<String>,
}

#[derive(Deserialize)]
struct Address {
    email: String,
    primary: bool,
    verified: bool,
}

impl GitHub {
    /// Uses `endpoints`, which are GitHub's own except in tests.
    #[must_use]
    pub fn new(app: OAuthApp, endpoints: Endpoints, http: Client) -> Self {
        Self {
            flow: Flow::new(app, &endpoints, http, SCOPES),
            identity: endpoints.identity,
        }
    }

    /// GitHub's own addresses.
    ///
    /// # Errors
    ///
    /// Never in practice: the addresses are fixed.
    pub fn endpoints() -> Result<Endpoints, AppError> {
        Endpoints::parse(
            "https://github.com/login/oauth/authorize",
            "https://github.com/login/oauth/access_token",
            "https://api.github.com/user",
        )
    }

    /// The list of addresses is one level below the profile.
    fn emails_url(&self) -> Url {
        let mut url = self.identity.clone();
        url.set_path(&format!("{}/emails", url.path()));
        url
    }
}

#[async_trait]
impl SocialProvider for GitHub {
    fn authorize_url(&self, state: &SecretString, verifier: &SecretString) -> Url {
        self.flow.authorize_url(state, verifier)
    }

    async fn fetch_identity(
        &self,
        code: SecretString,
        verifier: SecretString,
    ) -> Result<SocialIdentity, AppError> {
        let token = self.flow.access_token(&code, &verifier).await?;
        let profile: Profile = self.flow.get(self.identity.clone(), &token).await?;
        // The address in the profile is only what the user chose to show, checked or not.
        let addresses: Vec<Address> = self.flow.get(self.emails_url(), &token).await?;
        let email = addresses
            .into_iter()
            .find(|address| address.primary && address.verified);
        Ok(SocialIdentity {
            provider: ProviderName::GitHub,
            account_id: profile.id.to_string(),
            verified_email: email.and_then(|address| Email::parse(&address.email).ok()),
            name: profile.name.unwrap_or(profile.login),
            image: profile.avatar_url,
        })
    }
}
