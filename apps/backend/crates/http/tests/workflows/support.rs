//! A server for one test, and a browser that remembers cookies.

use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex},
};

use async_trait::async_trait;
use axum::{
    Router,
    body::Body,
    http::{
        HeaderMap, Method, Request, StatusCode,
        header::{CONTENT_TYPE, COOKIE, ORIGIN, SET_COOKIE},
    },
};
use backend_application::accounts::SocialProviders;
use backend_domain::{
    accounts::{code::EmailMessage, email::Email, ports::EmailSender},
    error::AppError,
    storage::{ports::FileStorage, upload::UploadPlan},
};
use backend_http::{
    container::{Adapters, Container},
    router::router,
    settings::Settings,
};
use backend_infra::{
    http_client,
    oauth::{Endpoints, OAuthApp, github::GitHub, google::Google},
    stripe::client::{Stripe, StripeAccount},
    system::SystemClock,
};
use http_body_util::BodyExt;
use secrecy::ExposeSecret;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use url::Url;

use crate::contract;

pub(crate) const WEB: &str = "https://web.example";
pub(crate) const SECRET: &str = "real-proxy-secret";
pub(crate) const WEBHOOK_SECRET: &str = "whsec_test";
pub(crate) const EMAIL: &str = "an@example.com";
pub(crate) const PASSWORD: &str = "correct horse";

/// Keeps the newest mail.
#[derive(Default)]
pub(crate) struct Inbox(Mutex<String>);

#[async_trait]
impl EmailSender for Inbox {
    async fn send(&self, _: &Email, message: &EmailMessage) -> Result<(), AppError> {
        message
            .text
            .expose_secret()
            .clone_into(&mut self.0.lock().unwrap());
        Ok(())
    }
}

/// Deletes nothing, but remembers what.
#[derive(Default)]
struct Files(Mutex<Vec<String>>);

#[async_trait]
impl FileStorage for Files {
    async fn sign_upload(&self, plan: &UploadPlan) -> Result<Url, AppError> {
        Url::parse(&format!("https://files.example/{}", plan.key)).map_err(AppError::internal)
    }

    async fn exists(&self, _: &str) -> Result<bool, AppError> {
        Ok(true)
    }

    async fn delete(&self, key: &str) -> Result<(), AppError> {
        self.0.lock().unwrap().push(key.to_owned());
        Ok(())
    }
}

/// An API as in production, with limits and `Secure` cookies.
pub(crate) struct Api {
    pub(crate) router: Router,
    pub(crate) pool: PgPool,
    inbox: Arc<Inbox>,
    files: Arc<Files>,
}

impl Api {
    pub(crate) fn new(pool: PgPool) -> Self {
        Self::with_provider(pool, "http://127.0.0.1:1")
    }

    /// `provider` is the address of the server that plays Google, GitHub and Stripe.
    pub(crate) fn with_provider(pool: PgPool, provider: &str) -> Self {
        let inbox = Arc::new(Inbox::default());
        let files = Arc::new(Files::default());
        let adapters = Adapters {
            pool: pool.clone(),
            emails: inbox.clone(),
            social: providers(provider),
            files: files.clone(),
            payments: Arc::new(stripe(provider)),
            clock: Arc::new(SystemClock),
        };
        let router = router(Container::with(&settings(), adapters).unwrap());
        Self {
            router,
            pool,
            inbox,
            files,
        }
    }

    pub(crate) fn browser(&self) -> Browser {
        Browser {
            router: self.router.clone(),
            cookies: BTreeMap::new(),
        }
    }

    pub(crate) fn deleted_files(&self) -> Vec<String> {
        self.files.0.lock().unwrap().clone()
    }

    /// The code in the newest mail.
    pub(crate) fn code(&self) -> String {
        self.inbox
            .0
            .lock()
            .unwrap()
            .rsplit(' ')
            .next()
            .unwrap()
            .to_owned()
    }

    /// Adds a user who can sign in with `PASSWORD`.
    pub(crate) async fn add_user(&self) {
        let mut browser = self.browser();
        let body = json!({ "name": "An", "email": EMAIL, "password": PASSWORD });
        browser
            .post("/api/v1/auth/sign-up", body)
            .await
            .expect(StatusCode::NO_CONTENT);
        self.execute(r#"UPDATE "user" SET "emailVerified" = true"#)
            .await;
    }

    /// A browser in which an admin is signed in.
    pub(crate) async fn admin(&self) -> Browser {
        self.add_user().await;
        self.execute(r#"UPDATE "user" SET role = 'admin'"#).await;
        let mut browser = self.browser();
        browser.sign_in().await.expect(StatusCode::NO_CONTENT);
        browser
    }

    pub(crate) async fn execute(&self, sql: &'static str) {
        sqlx::raw_sql(sql).execute(&self.pool).await.unwrap();
    }

    pub(crate) async fn count(&self, sql: &'static str) -> i64 {
        sqlx::query_scalar(sql).fetch_one(&self.pool).await.unwrap()
    }
}

fn settings() -> Settings {
    let variables = [
        ("FRONTEND_URL", WEB),
        ("API_BASE_URL", WEB),
        ("PROXY_SHARED_SECRET", SECRET),
        ("DATABASE_URL", "unused"),
        ("AUTH_GITHUB_CLIENT_ID", "unused"),
        ("AUTH_GITHUB_CLIENT_SECRET", "unused"),
        ("AUTH_GOOGLE_CLIENT_ID", "unused"),
        ("AUTH_GOOGLE_CLIENT_SECRET", "unused"),
        ("RESEND_API_KEY", "unused"),
        ("EMAIL_FROM", "unused"),
        ("STORAGE_ACCESS_KEY_ID", "unused"),
        ("STORAGE_SECRET_ACCESS_KEY", "unused"),
        ("STORAGE_BUCKET", "unused"),
        ("STRIPE_SECRET_KEY", "unused"),
        ("STRIPE_WEBHOOK_SECRET", "unused"),
    ];
    Settings::read(variables.map(|(name, value)| (name.to_owned(), value.to_owned()))).unwrap()
}

fn stripe(address: &str) -> Stripe {
    let account = StripeAccount {
        secret_key: "sk_test_fake".into(),
        webhook_secret: WEBHOOK_SECRET.into(),
        api: address.parse().unwrap(),
        web: WEB.parse().unwrap(),
    };
    Stripe::new(
        account,
        http_client::build().unwrap(),
        Arc::new(SystemClock),
    )
}

fn providers(address: &str) -> SocialProviders {
    let url = |path: &str| format!("{address}{path}").parse().unwrap();
    let endpoints = |name: &str| Endpoints {
        authorize: url(&format!("/{name}/authorize")),
        token: url(&format!("/{name}/token")),
        identity: url(&format!("/{name}/user")),
    };
    let app = |name: &str| OAuthApp {
        client_id: format!("{name}-id"),
        client_secret: "client-secret".into(),
        redirect_url: format!("{WEB}/api/auth/callback/{name}").parse().unwrap(),
    };
    let http = http_client::build().unwrap();
    SocialProviders {
        google: Arc::new(Google::new(
            app("google"),
            endpoints("google"),
            http.clone(),
        )),
        github: Arc::new(GitHub::new(app("github"), endpoints("github"), http)),
    }
}

/// Sends requests from the web app and keeps cookies like a browser.
pub(crate) struct Browser {
    router: Router,
    pub(crate) cookies: BTreeMap<String, String>,
}

impl Browser {
    pub(crate) async fn get(&mut self, path: &str) -> Answer {
        self.send(Request::get(path).body(Body::empty()).unwrap())
            .await
    }

    pub(crate) async fn post(&mut self, path: &str, body: Value) -> Answer {
        self.request(Method::POST, path, body).await
    }

    pub(crate) async fn request(&mut self, method: Method, path: &str, body: Value) -> Answer {
        let request = Request::builder()
            .method(method)
            .uri(path)
            .header(ORIGIN, WEB)
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_string()))
            .unwrap();
        self.send(request).await
    }

    pub(crate) async fn sign_in(&mut self) -> Answer {
        let body = json!({ "email": EMAIL, "password": PASSWORD });
        self.post("/api/v1/auth/sign-in/password", body).await
    }

    /// Sends any request, together with the cookies.
    pub(crate) async fn send(&mut self, mut request: Request<Body>) -> Answer {
        if !self.cookies.is_empty() {
            let pairs = self
                .cookies
                .iter()
                .map(|(name, value)| format!("{name}={value}"));
            let header = pairs.collect::<Vec<_>>().join("; ").parse().unwrap();
            request.headers_mut().insert(COOKIE, header);
        }
        let (method, path) = (request.method().clone(), request.uri().path().to_owned());
        let response = self.router.clone().oneshot(request).await.unwrap();
        let (parts, body) = response.into_parts();
        self.remember(&parts.headers);
        let bytes = body.collect().await.unwrap().to_bytes();
        let body = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
        contract::check(&method, &path, parts.status, &body);
        Answer {
            status: parts.status,
            headers: parts.headers,
            body,
        }
    }

    fn remember(&mut self, headers: &HeaderMap) {
        for cookie in headers.get_all(SET_COOKIE) {
            let cookie = cookie.to_str().unwrap();
            let (name, value) = cookie.split(';').next().unwrap().split_once('=').unwrap();
            if cookie.contains("Max-Age=0") {
                self.cookies.remove(name);
            } else {
                self.cookies.insert(name.to_owned(), value.to_owned());
            }
        }
    }
}

/// A response.
#[derive(Debug)]
pub(crate) struct Answer {
    pub(crate) status: StatusCode,
    pub(crate) headers: HeaderMap,
    pub(crate) body: Value,
}

impl Answer {
    #[track_caller]
    pub(crate) fn expect(self, status: StatusCode) -> Self {
        assert_eq!(self.status, status, "{:?}", self.body);
        self
    }

    /// Checks that this is a problem with the given status and code.
    #[track_caller]
    pub(crate) fn expect_problem(self, status: u16, code: &str) {
        assert_eq!(
            (self.status.as_u16(), &self.body["code"]),
            (status, &json!(code))
        );
    }
}
