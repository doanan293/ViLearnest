//! The rules for signing up, in and out.

use std::sync::{Arc, atomic::Ordering};

use crate::fakes::{
    FakeClock, FakeIds,
    accounts::{FakeAccounts, FakeHasher, FakeInbox, FakeProvider, FakeSecrets},
};
use backend_application::accounts::{
    CodeChecker, PasswordChecker, SessionStarter, SocialProviders,
    check_email_exists::CheckEmailExists, finish_social_sign_in::FinishSocialSignIn,
    get_session::GetSession, reset_password::ResetPassword, send_code::SendCode,
    sign_in_with_code::SignInWithCode, sign_in_with_password::SignInWithPassword,
    sign_out::SignOut, sign_up::SignUp, verify_email::VerifyEmail,
};
use backend_domain::{
    accounts::{
        code::CodePurpose::{self, ResetPassword as Reset, SignIn, VerifyEmail as Verify},
        email::Email,
        session::NewSession,
        social::{ProviderName, SocialIdentity},
        user::Ban,
    },
    error::{AppError, ErrorKind},
    ports::Clock,
};
use secrecy::{ExposeSecret, SecretString};
use time::Duration;

const EMAIL: &str = "an@example.com";
const PASSWORD: &str = "correct horse";

struct World {
    store: Arc<FakeAccounts>,
    hasher: Arc<FakeHasher>,
    secrets: Arc<FakeSecrets>,
    inbox: Arc<FakeInbox>,
    clock: Arc<FakeClock>,
}

impl World {
    fn new() -> Self {
        Self {
            store: Arc::default(),
            hasher: Arc::default(),
            secrets: Arc::default(),
            inbox: Arc::default(),
            clock: Arc::new(FakeClock::new()),
        }
    }

    /// A world where the user signed up and confirmed the address.
    async fn with_user() -> Self {
        let world = Self::new();
        world.sign_up(EMAIL, PASSWORD).await.unwrap();
        world
            .store
            .change(EMAIL, |row| row.user.is_email_verified = true);
        world
    }

    fn checker(&self) -> CodeChecker {
        CodeChecker::new(self.store.clone(), self.secrets.clone(), self.clock.clone())
    }

    fn starter(&self) -> SessionStarter {
        SessionStarter::new(self.store.clone(), self.secrets.clone(), self.clock.clone())
    }

    async fn sign_up(&self, email: &str, password: &str) -> Result<(), AppError> {
        SignUp::new(
            self.store.clone(),
            self.hasher.clone(),
            Arc::new(FakeIds::default()),
        )
        .execute("An", email, password.into())
        .await
    }

    async fn send(&self, email: &str, purpose: CodePurpose) -> Result<(), AppError> {
        SendCode::new(
            self.store.clone(),
            self.store.clone(),
            self.secrets.clone(),
            self.inbox.clone(),
            self.clock.clone(),
        )
        .execute(email, purpose)
        .await
    }

    async fn code(&self, purpose: CodePurpose) -> SecretString {
        self.send(EMAIL, purpose).await.unwrap();
        self.inbox.code_for(EMAIL)
    }

    fn passwords(&self) -> PasswordChecker {
        PasswordChecker::new(self.store.clone(), self.hasher.clone())
    }

    async fn verify(&self, code: &SecretString, password: &str) -> Result<(), AppError> {
        VerifyEmail::new(self.store.clone(), self.passwords(), self.checker())
            .execute(EMAIL, code, password.into())
            .await
    }

    async fn sign_in(&self, email: &str, password: &str) -> Result<NewSession, AppError> {
        SignInWithPassword::new(self.passwords(), self.starter())
            .execute(email, password.into())
            .await
    }

    async fn sign_in_with(&self, code: &SecretString) -> Result<NewSession, AppError> {
        SignInWithCode::new(self.store.clone(), self.checker(), self.starter())
            .execute(EMAIL, code)
            .await
    }

    async fn reset(&self, code: &SecretString, password: &str) -> Result<(), AppError> {
        ResetPassword::new(self.store.clone(), self.hasher.clone(), self.checker())
            .execute(EMAIL, code, password.into())
            .await
    }

    async fn sign_in_at_google(&self, email: Option<&str>) -> Result<NewSession, AppError> {
        let provider = Arc::new(FakeProvider(SocialIdentity {
            provider: ProviderName::Google,
            account_id: "42".to_owned(),
            verified_email: email.map(|email| Email::parse(email).unwrap()),
            name: String::new(),
            image: None,
        }));
        FinishSocialSignIn::new(
            SocialProviders {
                google: provider.clone(),
                github: provider,
            },
            self.store.clone(),
            Arc::new(FakeIds::default()),
            self.starter(),
        )
        .execute(ProviderName::Google, "code".into(), "verifier".into())
        .await
    }

    /// The signed-in address, and whether the session now ends seven days from now.
    async fn session(&self, token: &SecretString) -> Option<(String, bool)> {
        GetSession::new(self.store.clone(), self.secrets.clone(), self.clock.clone())
            .execute(token)
            .await
            .unwrap()
            .map(|active| {
                (
                    active.user.email.to_string(),
                    active.expires_at == self.clock.now() + Duration::WEEK,
                )
            })
    }
}

fn code_of<T>(result: Result<T, AppError>) -> &'static str {
    result.err().map_or("no error", |error| error.code)
}

#[tokio::test]
async fn a_new_user_confirms_the_address_and_signs_in() {
    let world = World::new();
    world.sign_up(" An@Example.com ", PASSWORD).await.unwrap();
    assert_eq!(
        code_of(world.sign_in(EMAIL, PASSWORD).await),
        "EMAIL_NOT_VERIFIED"
    );
    let code = world.code(Verify).await;
    world.verify(&code, PASSWORD).await.unwrap();
    let session = world.sign_in(EMAIL, PASSWORD).await.unwrap();
    assert_eq!(
        world.session(&session.token).await,
        Some((EMAIL.to_owned(), true))
    );
}

#[tokio::test]
async fn nobody_can_prepare_an_account_for_somebody_else() {
    let world = World::new();
    world.sign_up(EMAIL, "of the attacker").await.unwrap();
    let code = world.code(Verify).await;
    assert_eq!(
        code_of(world.verify(&code, PASSWORD).await),
        "INVALID_CREDENTIALS"
    );
    assert_eq!(
        code_of(world.sign_in(EMAIL, "of the attacker").await),
        "EMAIL_NOT_VERIFIED"
    );
    // A typing mistake does not cost the code.
    assert!(world.verify(&code, "of the attacker").await.is_ok());
}

#[tokio::test]
async fn an_address_waits_a_minute_for_its_next_mail() {
    let world = World::with_user().await;
    let code = world.code(SignIn).await;
    world.clock.advance(Duration::MINUTE - Duration::SECOND);
    world.send(EMAIL, SignIn).await.unwrap();
    assert_eq!(world.inbox.count(), 1);
    world.send(EMAIL, Reset).await.unwrap();
    assert_eq!(world.inbox.count(), 2, "another purpose has its own time");
    assert!(world.sign_in_with(&code).await.is_ok());
    world.send(EMAIL, SignIn).await.unwrap();
    assert_eq!(world.inbox.count(), 3, "a used code needs no wait");
}

#[tokio::test]
async fn signing_up_twice_looks_the_same_and_changes_nothing() {
    let world = World::with_user().await;
    let before = world.hasher.runs.load(Ordering::Relaxed);
    world.sign_up(EMAIL, "another password").await.unwrap();
    assert_eq!(world.hasher.runs.load(Ordering::Relaxed), before + 1);
    assert_eq!(world.store.users.lock().unwrap().len(), 1);
    assert!(world.sign_in(EMAIL, PASSWORD).await.is_ok());
}

#[tokio::test]
async fn sign_up_refuses_bad_input() {
    let world = World::new();
    assert_eq!(
        code_of(world.sign_up("an", PASSWORD).await),
        "INVALID_EMAIL"
    );
    assert_eq!(
        code_of(world.sign_up(EMAIL, "short").await),
        "INVALID_PASSWORD"
    );
}

#[tokio::test]
async fn a_code_has_six_digits_and_works_once() {
    let world = World::with_user().await;
    let code = world.code(SignIn).await;
    assert!(code.expose_secret().len() == 6 && code.expose_secret().parse::<u32>().is_ok());
    assert!(world.sign_in_with(&code).await.is_ok());
    assert_eq!(code_of(world.sign_in_with(&code).await), "INVALID_CODE");
}

#[tokio::test]
async fn a_code_lasts_five_minutes() {
    let world = World::with_user().await;
    let code = world.code(SignIn).await;
    world.clock.advance(Duration::minutes(5) - Duration::SECOND);
    assert!(world.sign_in_with(&code).await.is_ok());
    let code = world.code(SignIn).await;
    world.clock.advance(Duration::minutes(5));
    assert_eq!(code_of(world.sign_in_with(&code).await), "INVALID_CODE");
}

#[tokio::test]
async fn a_code_stops_after_three_wrong_tries() {
    let world = World::with_user().await;
    let code = world.code(SignIn).await;
    for _ in 0..3 {
        assert_eq!(
            code_of(world.sign_in_with(&"000000".into()).await),
            "INVALID_CODE"
        );
    }
    assert_eq!(code_of(world.sign_in_with(&code).await), "INVALID_CODE");
    world.clock.advance(Duration::MINUTE);
    let code = world.code(SignIn).await;
    assert!(
        world.sign_in_with(&code).await.is_ok(),
        "a new code has new tries"
    );
}

#[tokio::test]
async fn a_new_code_replaces_the_old_one() {
    let world = World::with_user().await;
    let old = world.code(SignIn).await;
    world.clock.advance(Duration::MINUTE);
    let new = world.code(SignIn).await;
    assert_eq!(code_of(world.sign_in_with(&old).await), "INVALID_CODE");
    assert!(world.sign_in_with(&new).await.is_ok());
}

#[tokio::test]
async fn a_code_for_one_purpose_fails_for_another() {
    let world = World::with_user().await;
    let code = world.code(Verify).await;
    assert_eq!(code_of(world.sign_in_with(&code).await), "INVALID_CODE");
    assert_eq!(
        code_of(world.reset(&code, "a new password").await),
        "INVALID_CODE"
    );
}

#[tokio::test]
async fn an_unknown_address_gets_no_mail_and_the_same_answer() {
    let world = World::with_user().await;
    for purpose in [Verify, SignIn, Reset] {
        world.send("nobody@example.com", purpose).await.unwrap();
    }
    assert_eq!(world.inbox.count(), 0);
}

#[tokio::test]
async fn an_unknown_address_costs_as_much_as_a_wrong_password() {
    let world = World::with_user().await;
    world.store.change(EMAIL, |row| {
        row.user.role = backend_domain::actor::Role::Admin;
    });
    let mut costs = Vec::new();
    for email in [EMAIL, "nobody@example.com"] {
        let before = world.hasher.runs.load(Ordering::Relaxed);
        let error = world.sign_in(email, "wrong password").await.unwrap_err();
        assert_eq!(
            (error.kind, error.code),
            (ErrorKind::Unauthenticated, "INVALID_CREDENTIALS")
        );
        costs.push(world.hasher.runs.load(Ordering::Relaxed) - before);
    }
    assert_eq!(costs, [1, 1]);
}

#[tokio::test]
async fn a_user_without_a_password_cannot_use_one() {
    let world = World::with_user().await;
    world.store.change(EMAIL, |row| row.password_hash = None);
    assert_eq!(
        code_of(world.sign_in(EMAIL, PASSWORD).await),
        "INVALID_CREDENTIALS"
    );
}

#[tokio::test]
async fn a_wrong_password_never_reveals_the_state_of_the_account() {
    let world = World::new();
    world.sign_up(EMAIL, PASSWORD).await.unwrap();
    world
        .store
        .change(EMAIL, |row| row.user.ban = Some(Ban { until: None }));
    assert_eq!(
        code_of(world.sign_in(EMAIL, "wrong password").await),
        "INVALID_CREDENTIALS"
    );
    assert_eq!(
        code_of(world.sign_in(EMAIL, "short").await),
        "INVALID_CREDENTIALS"
    );
}

#[tokio::test]
async fn a_ban_works_at_once_and_until_its_end() {
    let world = World::with_user().await;
    let session = world.sign_in(EMAIL, PASSWORD).await.unwrap();
    let until = world.clock.now() + Duration::hours(1);
    world
        .store
        .change(EMAIL, |row| row.user.ban = Some(Ban { until: Some(until) }));
    assert_eq!(world.session(&session.token).await, None);
    assert_eq!(code_of(world.sign_in(EMAIL, PASSWORD).await), "USER_BANNED");
    let code = world.code(SignIn).await;
    assert_eq!(code_of(world.sign_in_with(&code).await), "USER_BANNED");
    world.clock.advance(Duration::hours(1));
    assert!(world.sign_in(EMAIL, PASSWORD).await.is_ok());
    assert!(world.session(&session.token).await.is_some());
}

#[tokio::test]
async fn resetting_a_password_ends_every_session() {
    let world = World::with_user().await;
    let first = world.sign_in(EMAIL, PASSWORD).await.unwrap();
    let second = world.sign_in(EMAIL, PASSWORD).await.unwrap();
    let code = world.code(Reset).await;
    assert_eq!(
        code_of(world.reset(&code, "short").await),
        "INVALID_PASSWORD"
    );
    world.reset(&code, "a new password").await.unwrap();
    assert_eq!(world.session(&first.token).await, None);
    assert_eq!(world.session(&second.token).await, None);
    assert_eq!(
        code_of(world.sign_in(EMAIL, PASSWORD).await),
        "INVALID_CREDENTIALS"
    );
    assert!(world.sign_in(EMAIL, "a new password").await.is_ok());
}

#[tokio::test]
async fn a_code_takes_over_an_account_that_somebody_else_prepared() {
    let world = World::new();
    world.sign_up(EMAIL, "attacker's password").await.unwrap();
    let code = world.code(SignIn).await;
    let session = world.sign_in_with(&code).await.unwrap();
    assert!(world.session(&session.token).await.is_some());
    let row = world.store.user(EMAIL).unwrap();
    assert!(row.user.is_email_verified);
    assert_eq!(row.password_hash, None);
}

#[tokio::test]
async fn a_session_is_extended_only_after_a_day_and_ends_after_seven() {
    let world = World::with_user().await;
    let token = world.sign_in(EMAIL, PASSWORD).await.unwrap().token;
    let (extended, unchanged) = (
        Some((EMAIL.to_owned(), true)),
        Some((EMAIL.to_owned(), false)),
    );
    world.clock.advance(Duration::DAY - Duration::SECOND);
    assert_eq!(world.session(&token).await, unchanged);
    world.clock.advance(Duration::SECOND);
    assert_eq!(world.session(&token).await, extended);
    world.clock.advance(Duration::SECOND);
    assert_eq!(world.session(&token).await, unchanged);
    world.clock.advance(Duration::WEEK - Duration::seconds(2));
    assert_eq!(world.session(&token).await, extended);
    world.clock.advance(Duration::WEEK);
    assert_eq!(world.session(&token).await, None);
}

#[tokio::test]
async fn signing_out_ends_only_this_session() {
    let world = World::with_user().await;
    let here = world.sign_in(EMAIL, PASSWORD).await.unwrap();
    let elsewhere = world.sign_in(EMAIL, PASSWORD).await.unwrap();
    let sign_out = SignOut::new(world.store.clone(), world.secrets.clone());
    sign_out.execute(&here.token).await.unwrap();
    sign_out.execute(&"unknown".into()).await.unwrap();
    assert_eq!(world.session(&here.token).await, None);
    assert!(world.session(&elsewhere.token).await.is_some());
}

#[tokio::test]
async fn the_sign_up_form_can_ask_whether_an_address_is_taken() {
    let world = World::with_user().await;
    let check = CheckEmailExists::new(world.store.clone());
    assert!(check.execute("AN@example.com").await.unwrap());
    assert!(!check.execute("nobody@example.com").await.unwrap());
}

#[tokio::test]
async fn a_new_person_from_google_gets_an_account() {
    let world = World::new();
    let session = world.sign_in_at_google(Some(EMAIL)).await.unwrap();
    assert!(world.session(&session.token).await.is_some());
    let user = world.store.user(EMAIL).unwrap().user;
    assert!(user.is_email_verified && user.name == "an");
    world.sign_in_at_google(Some(EMAIL)).await.unwrap();
    assert_eq!(world.store.users.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn an_address_that_google_did_not_check_is_refused() {
    let world = World::with_user().await;
    assert_eq!(
        code_of(world.sign_in_at_google(None).await),
        "SOCIAL_EMAIL_NOT_VERIFIED"
    );
    assert_eq!(world.store.links.lock().unwrap().len(), 0);
}

#[tokio::test]
async fn a_linked_account_works_even_when_the_address_changed() {
    let world = World::with_user().await;
    world.sign_in_at_google(Some(EMAIL)).await.unwrap();
    let session = world.sign_in_at_google(None).await.unwrap();
    assert!(world.session(&session.token).await.is_some());
    assert!(
        world.sign_in(EMAIL, PASSWORD).await.is_ok(),
        "the password stays"
    );
}

#[tokio::test]
async fn linking_removes_what_somebody_else_prepared() {
    let world = World::new();
    world.sign_up(EMAIL, "attacker's password").await.unwrap();
    world.sign_in_at_google(Some(EMAIL)).await.unwrap();
    let error = world.sign_in(EMAIL, "attacker's password").await;
    assert_eq!(code_of(error), "INVALID_CREDENTIALS");
}

#[tokio::test]
async fn a_banned_user_cannot_come_in_through_google() {
    let world = World::with_user().await;
    world
        .store
        .change(EMAIL, |row| row.user.ban = Some(Ban { until: None }));
    assert_eq!(
        code_of(world.sign_in_at_google(Some(EMAIL)).await),
        "USER_BANNED"
    );
}
