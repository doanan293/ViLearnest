//! Signing in with other services.

pub mod github;
pub mod google;

use backend_domain::{accounts::errors::social_sign_in_failed, error::AppError};
use oauth2::{
    AuthType, AuthUrl, AuthorizationCode, ClientId, ClientSecret, CsrfToken, EndpointNotSet,
    EndpointSet, PkceCodeChallenge, PkceCodeVerifier, RedirectUrl, Scope, TokenResponse, TokenUrl,
    basic::BasicClient,
};
use reqwest::Client;
use secrecy::{ExposeSecret, SecretString};
use serde::de::DeserializeOwned;
use url::Url;

type ReadyClient =
    BasicClient<EndpointSet, EndpointNotSet, EndpointNotSet, EndpointNotSet, EndpointSet>;

/// What a provider knows about our app.
#[derive(Clone, Debug)]
pub struct OAuthApp {
    /// Public id of the app.
    pub client_id: String,
    /// Proves that a request comes from us.
    pub client_secret: SecretString,
    /// Where the provider sends the browser back to.
    pub redirect_url: Url,
}

/// The three addresses of a provider.
#[derive(Clone, Debug)]
pub struct Endpoints {
    /// The page for the user.
    pub authorize: Url,
    /// Exchanges a code for a token.
    pub token: Url,
    /// Tells who the user is.
    pub identity: Url,
}

impl Endpoints {
    fn parse(authorize: &str, token: &str, identity: &str) -> Result<Self, AppError> {
        let parse = |address| Url::parse(address).map_err(AppError::internal);
        Ok(Self {
            authorize: parse(authorize)?,
            token: parse(token)?,
            identity: parse(identity)?,
        })
    }
}

/// The part that all providers share.
#[derive(Clone, Debug)]
struct Flow {
    client: ReadyClient,
    http: Client,
    scopes: &'static [&'static str],
}

impl Flow {
    fn new(app: OAuthApp, ends: &Endpoints, http: Client, scopes: &'static [&'static str]) -> Self {
        let client = BasicClient::new(ClientId::new(app.client_id))
            .set_client_secret(ClientSecret::new(
                app.client_secret.expose_secret().to_owned(),
            ))
            .set_auth_uri(AuthUrl::from_url(ends.authorize.clone()))
            .set_token_uri(TokenUrl::from_url(ends.token.clone()))
            .set_redirect_uri(RedirectUrl::from_url(app.redirect_url))
            .set_auth_type(AuthType::RequestBody);
        Self {
            client,
            http,
            scopes,
        }
    }

    fn authorize_url(&self, state: &SecretString, verifier: &SecretString) -> Url {
        let verifier = PkceCodeVerifier::new(verifier.expose_secret().to_owned());
        let state = state.expose_secret().to_owned();
        let (url, _) = self
            .client
            .authorize_url(|| CsrfToken::new(state))
            .add_scopes(
                self.scopes
                    .iter()
                    .map(|scope| Scope::new((*scope).to_owned())),
            )
            .set_pkce_challenge(PkceCodeChallenge::from_code_verifier_sha256(&verifier))
            .url();
        url
    }

    async fn access_token(
        &self,
        code: &SecretString,
        verifier: &SecretString,
    ) -> Result<SecretString, AppError> {
        let send = |request| send(self.http.clone(), request);
        let answer = self
            .client
            .exchange_code(AuthorizationCode::new(code.expose_secret().to_owned()))
            .set_pkce_verifier(PkceCodeVerifier::new(verifier.expose_secret().to_owned()))
            .request_async(&send)
            .await
            .map_err(|error| social_sign_in_failed().caused_by(error.to_string()))?;
        Ok(answer.access_token().secret().as_str().into())
    }

    async fn get<T: DeserializeOwned>(
        &self,
        url: Url,
        token: &SecretString,
    ) -> Result<T, AppError> {
        let request = self.http.get(url).bearer_auth(token.expose_secret());
        let answer = async { request.send().await?.error_for_status()?.json().await };
        answer
            .await
            .map_err(|error: reqwest::Error| social_sign_in_failed().caused_by(error))
    }
}

/// Lets the `oauth2` crate use our client.
async fn send(
    client: Client,
    request: http::Request<Vec<u8>>,
) -> Result<http::Response<Vec<u8>>, reqwest::Error> {
    let answer = client.execute(request.try_into()?).await?;
    let (status, headers) = (answer.status(), answer.headers().clone());
    let mut response = http::Response::new(answer.bytes().await?.to_vec());
    *response.status_mut() = status;
    *response.headers_mut() = headers;
    Ok(response)
}
