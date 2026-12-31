//! Settings, read from the environment once at start.

use std::collections::BTreeMap;

use figment::{
    Figment,
    error::Kind,
    providers::{Env, Serialized},
};
use secrecy::{ExposeSecret, SecretString};
use serde::{Deserialize, Deserializer, de::Error};
use url::Url;

/// Work without real providers. Only used with `APP_ENV=development`.
const DEVELOPMENT: [(&str, &str); 14] = [
    ("frontend_url", "http://localhost:3000"),
    ("api_base_url", "http://localhost:5000"),
    ("proxy_shared_secret", "mock-proxy-secret"),
    ("auth_github_client_id", "mock-github-id"),
    ("auth_github_client_secret", "mock-github-secret"),
    ("auth_google_client_id", "mock-google-id"),
    ("auth_google_client_secret", "mock-google-secret"),
    ("resend_api_key", "mock-resend-key"),
    ("email_from", "onboarding@resend.dev"),
    ("aws_access_key_id", "mock-access-key"),
    ("aws_secret_access_key", "mock-secret-key"),
    ("aws_bucket_name", "mock-bucket"),
    ("stripe_secret_key", "mock-secret-key"),
    ("stripe_webhook_secret", "mock-webhook-secret"),
];
/// The storage in `docker-compose.yml`, used in development unless another one is given.
/// With a name instead of a number, S3 clients would look for the bucket at `mock-bucket.localhost`.
const DEVELOPMENT_STORAGE: (&str, &str) = ("aws_endpoint_url_s3", "http://127.0.0.1:9000");
/// Used everywhere when nothing else is given.
const DEFAULTS: [(&str, &str); 4] = [
    ("app_env", "production"),
    ("port", "5000"),
    ("aws_region", "us-east-1"),
    ("trusted_origins", ""),
];
/// The older name of `AWS_BUCKET_NAME`, which wins when both are set.
const OLD_BUCKET_NAME: &str = "next_public_s3_bucket_name_images";

/// Where the server runs.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum AppEnv {
    /// A developer's computer or a test: providers may be missing.
    Development,
    /// Everything must be configured. This is the default, so forgetting it is safe.
    Production,
}

/// Why the server cannot start.
#[derive(Debug, Eq, PartialEq, thiserror::Error)]
pub enum SettingsError {
    /// The variable is not set, or empty.
    #[error("{0} is missing")]
    Missing(String),
    /// The variable cannot be used. The value is left out because it may be a secret.
    #[error("{0} has the wrong form")]
    Invalid(String),
}

/// Values that differ per deployment. Each field is an environment variable in lower case.
#[derive(Debug, Deserialize)]
pub struct Settings {
    /// Decides whether providers may be missing.
    pub app_env: AppEnv,
    /// Port the server listens on.
    #[serde(deserialize_with = "port")]
    pub port: u16,
    /// Address of the web app.
    pub frontend_url: Url,
    /// Public address of this API.
    pub api_base_url: Url,
    /// More origins that may send requests with a cookie, separated by commas.
    pub trusted_origins: String,
    /// Proves that the visitor's address comes from our own web server.
    pub proxy_shared_secret: SecretString,
    /// `PostgreSQL` connection.
    pub database_url: SecretString,
    /// GitHub sign-in.
    pub auth_github_client_id: String,
    /// GitHub sign-in.
    pub auth_github_client_secret: SecretString,
    /// Google sign-in.
    pub auth_google_client_id: String,
    /// Google sign-in.
    pub auth_google_client_secret: SecretString,
    /// Password of Resend's SMTP service.
    pub resend_api_key: SecretString,
    /// Sender of every email.
    pub email_from: String,
    /// File storage.
    pub aws_access_key_id: String,
    /// File storage.
    pub aws_secret_access_key: SecretString,
    /// Region of the bucket.
    pub aws_region: String,
    /// Address of a storage service that is not AWS.
    pub aws_endpoint_url_s3: Option<Url>,
    /// Bucket of course files and pictures.
    pub aws_bucket_name: String,
    /// Payments.
    pub stripe_secret_key: SecretString,
    /// Proves that a payment event comes from Stripe.
    pub stripe_webhook_secret: SecretString,
}

impl Settings {
    /// Reads the settings from the environment.
    ///
    /// # Errors
    ///
    /// Returns the name of the variable that is missing or has the wrong form.
    pub fn from_env() -> Result<Self, SettingsError> {
        Self::read(environment())
    }

    /// Reads the settings from `variables`, given as name and value.
    ///
    /// # Errors
    ///
    /// The same as [`Settings::from_env`].
    pub fn read(
        variables: impl IntoIterator<Item = (String, String)>,
    ) -> Result<Self, SettingsError> {
        let mut given = normalize(variables);
        if let Some(bucket) = given.remove(OLD_BUCKET_NAME) {
            given.insert("aws_bucket_name".to_owned(), bucket);
        }
        let is_development = given
            .get("app_env")
            .is_some_and(|value| value == "development");
        let mut figment = Figment::from(Serialized::defaults(BTreeMap::from(DEFAULTS)));
        if is_development {
            figment = figment
                .merge(Serialized::defaults(BTreeMap::from(DEVELOPMENT)))
                .merge(Serialized::defaults(BTreeMap::from([DEVELOPMENT_STORAGE])));
        } else if let Some((name, _)) = given.iter().find(|(_, value)| value.starts_with("mock-")) {
            return Err(SettingsError::Invalid(name.to_uppercase()));
        }
        figment
            .merge(Serialized::defaults(given))
            .extract()
            .map_err(|error| explain(&error))
    }

    /// Origins that may send requests with a cookie.
    #[must_use]
    pub fn trusted_origins(&self) -> Vec<String> {
        let more = self
            .trusted_origins
            .split(',')
            .map(|origin| origin.trim().trim_end_matches('/'));
        std::iter::once(self.frontend_url.origin().ascii_serialization())
            .chain(more.filter(|origin| !origin.is_empty()).map(str::to_owned))
            .collect()
    }
}

/// Reads only the database address, for tools that need nothing else.
///
/// # Errors
///
/// When `DATABASE_URL` is missing.
pub fn database_url_from_env() -> Result<SecretString, SettingsError> {
    normalize(environment())
        .remove("database_url")
        .map(SecretString::from)
        .ok_or_else(|| SettingsError::Missing("DATABASE_URL".to_owned()))
}

/// Makes sure that a tool changes the database that the person means.
///
/// # Errors
///
/// When `expected` is not the host in the address of the database.
pub fn check_database_host(database_url: &SecretString, expected: &str) -> Result<(), String> {
    let url = Url::parse(database_url.expose_secret()).ok();
    let host = url.as_ref().and_then(Url::host_str).unwrap_or("unknown");
    if host == expected {
        return Ok(());
    }
    Err(format!(
        "DATABASE_URL points at {host}, not at {expected}: nothing was changed"
    ))
}

fn environment() -> impl Iterator<Item = (String, String)> {
    Env::raw()
        .iter()
        .map(|(name, value)| (name.into_string(), value))
        .collect::<Vec<_>>()
        .into_iter()
}

/// A line without a value in `.env` means the same as no line.
fn normalize(variables: impl IntoIterator<Item = (String, String)>) -> BTreeMap<String, String> {
    variables
        .into_iter()
        .filter(|(_, value)| !value.trim().is_empty())
        .map(|(name, value)| (name.to_lowercase(), value))
        .collect()
}

fn port<'de, D: Deserializer<'de>>(deserializer: D) -> Result<u16, D::Error> {
    String::deserialize(deserializer)?
        .parse()
        .map_err(D::Error::custom)
}

fn explain(error: &figment::Error) -> SettingsError {
    match &error.kind {
        Kind::MissingField(name) => SettingsError::Missing(name.to_uppercase()),
        _ => SettingsError::Invalid(error.path.join(".").to_uppercase()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn variables(list: &[(&str, &str)]) -> Vec<(String, String)> {
        list.iter()
            .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
            .collect()
    }

    fn production() -> Vec<(String, String)> {
        let mut all: Vec<_> = DEVELOPMENT
            .iter()
            .map(|(name, value)| (name.to_uppercase(), value.replace("mock-", "real-")))
            .collect();
        all.push((
            "DATABASE_URL".to_owned(),
            "postgres://u:hunter2@db/app".to_owned(),
        ));
        all
    }

    fn with(mut base: Vec<(String, String)>, more: &[(&str, &str)]) -> Vec<(String, String)> {
        base.extend(variables(more));
        base
    }

    #[test]
    fn production_starts_with_every_variable() {
        let settings = Settings::read(production()).unwrap();
        assert_eq!(settings.app_env, AppEnv::Production);
        assert_eq!(settings.port, 5000);
    }

    fn without(missing: &str) -> Vec<(String, String)> {
        production()
            .into_iter()
            .filter(|(name, _)| name != missing)
            .collect()
    }

    #[test]
    fn production_names_each_missing_or_empty_variable() {
        for (name, _) in production() {
            let missing = SettingsError::Missing(name.clone());
            assert_eq!(Settings::read(without(&name)).unwrap_err(), missing);
            let empty = with(without(&name), &[(&name, " ")]);
            assert_eq!(Settings::read(empty).unwrap_err(), missing);
        }
    }

    #[test]
    fn production_refuses_mock_values() {
        let given = with(production(), &[("STRIPE_SECRET_KEY", "mock-secret-key")]);
        let error = Settings::read(given).unwrap_err();
        assert_eq!(
            error,
            SettingsError::Invalid("STRIPE_SECRET_KEY".to_owned())
        );
    }

    #[test]
    fn development_needs_only_the_database() {
        let database = ("DATABASE_URL", "postgres://localhost/app");
        assert!(Settings::read(variables(&[("APP_ENV", "development"), database])).is_ok());
        let error = Settings::read(variables(&[("APP_ENV", "development")])).unwrap_err();
        assert_eq!(error, SettingsError::Missing("DATABASE_URL".to_owned()));
    }

    #[test]
    fn development_uses_the_storage_that_is_given() {
        let given = [
            ("APP_ENV", "development"),
            ("DATABASE_URL", "postgres://localhost/app"),
            ("AWS_ENDPOINT_URL_S3", "https://storage.example"),
        ];
        let settings = Settings::read(variables(&given)).unwrap();
        let address = Url::parse("https://storage.example").unwrap();
        assert_eq!(settings.aws_endpoint_url_s3, Some(address));
    }

    #[test]
    fn only_development_uses_the_local_storage() {
        let given = [
            ("APP_ENV", "development"),
            ("DATABASE_URL", "postgres://localhost/app"),
        ];
        let local = Settings::read(variables(&given)).unwrap();
        let address = Url::parse("http://127.0.0.1:9000").unwrap();
        assert_eq!(local.aws_endpoint_url_s3, Some(address));
        let live = Settings::read(production()).unwrap();
        assert_eq!(live.aws_endpoint_url_s3, None);
    }

    #[test]
    fn a_wrong_value_is_named_but_not_shown() {
        for name in ["PORT", "FRONTEND_URL", "APP_ENV"] {
            let error = Settings::read(with(production(), &[(name, "hunter2")])).unwrap_err();
            assert_eq!(error.to_string(), format!("{name} has the wrong form"));
        }
    }

    #[test]
    fn debug_output_hides_secrets() {
        let output = format!("{:?}", Settings::read(production()).unwrap());
        assert!(!output.contains("hunter2"));
        for (name, value) in DEVELOPMENT {
            let is_secret = name.contains("secret") || name == "resend_api_key";
            let shown = output.contains(&value.replace("mock-", "real-"));
            assert!(!(is_secret && shown), "{name} is shown");
        }
    }

    #[test]
    fn a_value_of_digits_stays_text() {
        let given = with(production(), &[("AUTH_GITHUB_CLIENT_ID", "0012e5")]);
        assert_eq!(
            Settings::read(given).unwrap().auth_github_client_id,
            "0012e5"
        );
    }

    #[test]
    fn the_old_bucket_name_wins() {
        let given = with(production(), &[("AWS_BUCKET_NAME", "new")]);
        assert_eq!(
            Settings::read(given.clone()).unwrap().aws_bucket_name,
            "new"
        );
        let given = with(given, &[("NEXT_PUBLIC_S3_BUCKET_NAME_IMAGES", "old")]);
        assert_eq!(Settings::read(given).unwrap().aws_bucket_name, "old");
    }

    #[test]
    fn trusted_origins_contain_the_web_and_the_listed_ones() {
        let more = [
            ("FRONTEND_URL", "https://example.com/vi/"),
            ("TRUSTED_ORIGINS", "vilearnest://app, https://b.example/"),
        ];
        let settings = Settings::read(with(production(), &more)).unwrap();
        assert_eq!(
            settings.trusted_origins(),
            [
                "https://example.com",
                "vilearnest://app",
                "https://b.example"
            ]
        );
    }

    #[test]
    fn a_tool_refuses_another_database() {
        let url = SecretString::from("postgres://u:hunter2@db.example:5432/app?sslmode=require");
        assert_eq!(check_database_host(&url, "db.example"), Ok(()));
        for other in ["localhost", "example", "", "db.example:5432"] {
            let error = check_database_host(&url, other).unwrap_err();
            assert!(error.contains("db.example") && !error.contains("hunter2"));
        }
        assert!(check_database_host(&"nonsense".into(), "nonsense").is_err());
    }
}
