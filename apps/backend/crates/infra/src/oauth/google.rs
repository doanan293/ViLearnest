//! Google.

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

const SCOPES: &[&str] = &["openid", "email", "profile"];

/// Signs people in with Google.
#[derive(Clone, Debug)]
pub struct Google {
    flow: Flow,
    identity: Url,
}

#[derive(Deserialize)]
struct UserInfo {
    sub: String,
    email: Option<String>,
    #[serde(default)]
    email_verified: bool,
    #[serde(default)]
    name: String,
    picture: Option<String>,
}

impl Google {
    /// Uses `endpoints`, which are Google's own except in tests.
    #[must_use]
    pub fn new(app: OAuthApp, endpoints: Endpoints, http: Client) -> Self {
        Self {
            flow: Flow::new(app, &endpoints, http, SCOPES),
            identity: endpoints.identity,
        }
    }

    /// Google's own addresses.
    ///
    /// # Errors
    ///
    /// Never in practice: the addresses are fixed.
    pub fn endpoints() -> Result<Endpoints, AppError> {
        Endpoints::parse(
            "https://accounts.google.com/o/oauth2/v2/auth",
            "https://oauth2.googleapis.com/token",
            "https://openidconnect.googleapis.com/v1/userinfo",
        )
    }
}

#[async_trait]
impl SocialProvider for Google {
    fn authorize_url(&self, state: &SecretString, verifier: &SecretString) -> Url {
        self.flow.authorize_url(state, verifier)
    }

    async fn fetch_identity(
        &self,
        code: SecretString,
        verifier: SecretString,
    ) -> Result<SocialIdentity, AppError> {
        let token = self.flow.access_token(&code, &verifier).await?;
        let info: UserInfo = self.flow.get(self.identity.clone(), &token).await?;
        let email = info.email.filter(|_| info.email_verified);
        Ok(SocialIdentity {
            provider: ProviderName::Google,
            account_id: info.sub,
            verified_email: email.and_then(|email| Email::parse(&email).ok()),
            name: info.name,
            image: info.picture,
        })
    }
}
