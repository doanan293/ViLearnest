//! Fakes of the account ports.

use std::{
    collections::HashMap,
    sync::{
        Mutex,
        atomic::{AtomicU32, Ordering},
    },
};

use async_trait::async_trait;
use backend_domain::{
    accounts::{
        code::{CodePurpose, EmailMessage, MAX_ATTEMPTS, RESEND_WAIT, StoredCode},
        email::Email,
        password::Password,
        ports::{
            CodeRepository, Credentials, EmailSender, NewUser, PasswordHasher, SecretGenerator,
            SessionRepository, SocialProvider, UserRepository,
        },
        session::Session,
        social::SocialIdentity,
        user::User,
    },
    actor::Role,
    error::AppError,
    ids::UserId,
};
use secrecy::{ExposeSecret, SecretString};
use time::OffsetDateTime;
use url::Url;

/// Users, codes and sessions, as one database would hold them.
#[derive(Default)]
pub(crate) struct FakeAccounts {
    pub(crate) users: Mutex<Vec<Credentials>>,
    pub(crate) sessions: Mutex<Vec<Session>>,
    /// Ids at providers, and whose they are.
    pub(crate) links: Mutex<Vec<(String, UserId)>>,
    codes: Mutex<HashMap<(String, CodePurpose), (StoredCode, i32)>>,
}

impl FakeAccounts {
    pub(crate) fn user(&self, email: &str) -> Option<Credentials> {
        self.users
            .lock()
            .unwrap()
            .iter()
            .find(|row| row.user.email.as_str() == email)
            .cloned()
    }

    pub(crate) fn change(&self, email: &str, edit: impl FnOnce(&mut Credentials)) {
        let mut users = self.users.lock().unwrap();
        edit(
            users
                .iter_mut()
                .find(|row| row.user.email.as_str() == email)
                .unwrap(),
        );
    }

    fn change_by_id(&self, id: &UserId, edit: impl FnOnce(&mut Credentials)) {
        edit(
            self.users
                .lock()
                .unwrap()
                .iter_mut()
                .find(|row| row.user.id == *id)
                .unwrap(),
        );
    }

    fn end_sessions(&self, id: &UserId) {
        self.sessions
            .lock()
            .unwrap()
            .retain(|session| session.user_id != *id);
    }
}

#[async_trait]
impl UserRepository for FakeAccounts {
    async fn find_by_email(&self, email: &Email) -> Result<Option<User>, AppError> {
        Ok(self.user(email.as_str()).map(|row| row.user))
    }

    async fn find_credentials(&self, email: &Email) -> Result<Option<Credentials>, AppError> {
        Ok(self.user(email.as_str()))
    }

    async fn create_with_password(&self, new: &NewUser) -> Result<bool, AppError> {
        if self.user(new.email.as_str()).is_some() {
            return Ok(false);
        }
        let user = User {
            id: new.id.clone(),
            name: new.name.clone(),
            email: new.email.clone(),
            is_email_verified: false,
            image: None,
            role: Role::User,
            ban: None,
        };
        let password_hash = Some(new.password_hash.clone());
        self.users.lock().unwrap().push(Credentials {
            user,
            password_hash,
        });
        Ok(true)
    }

    async fn find_by_social(&self, identity: &SocialIdentity) -> Result<Option<User>, AppError> {
        let links = self.links.lock().unwrap();
        let owner = links
            .iter()
            .find(|(account_id, _)| *account_id == identity.account_id);
        let users = self.users.lock().unwrap();
        Ok(owner.and_then(|(_, id)| {
            users
                .iter()
                .find(|row| row.user.id == *id)
                .map(|row| row.user.clone())
        }))
    }

    async fn create_with_social(
        &self,
        id: &UserId,
        email: &Email,
        identity: &SocialIdentity,
    ) -> Result<bool, AppError> {
        let new = NewUser {
            id: id.clone(),
            name: identity.display_name(email),
            email: email.clone(),
            password_hash: String::new(),
        };
        let is_new = self.create_with_password(&new).await?;
        if is_new {
            self.link_social(id, identity).await?;
        }
        Ok(is_new)
    }

    async fn link_social(&self, id: &UserId, identity: &SocialIdentity) -> Result<(), AppError> {
        let users = self.users.lock().unwrap().clone();
        if !users
            .iter()
            .any(|row| row.user.id == *id && row.user.is_email_verified)
        {
            self.claim(id).await?;
        }
        self.links
            .lock()
            .unwrap()
            .push((identity.account_id.clone(), id.clone()));
        Ok(())
    }

    async fn mark_email_verified(&self, id: &UserId) -> Result<(), AppError> {
        self.change_by_id(id, |row| row.user.is_email_verified = true);
        Ok(())
    }

    async fn claim(&self, id: &UserId) -> Result<(), AppError> {
        self.end_sessions(id);
        self.change_by_id(id, |row| {
            row.user.is_email_verified = true;
            row.password_hash = None;
        });
        Ok(())
    }

    async fn reset_password(&self, id: &UserId, password_hash: &str) -> Result<(), AppError> {
        self.end_sessions(id);
        self.change_by_id(id, |row| {
            row.user.is_email_verified = true;
            row.password_hash = Some(password_hash.to_owned());
        });
        Ok(())
    }
}

#[async_trait]
impl CodeRepository for FakeAccounts {
    async fn save(
        &self,
        email: &Email,
        purpose: CodePurpose,
        code: &StoredCode,
    ) -> Result<bool, AppError> {
        let key = (email.to_string(), purpose);
        let mut codes = self.codes.lock().unwrap();
        let is_early = codes
            .get(&key)
            .is_some_and(|(old, _)| old.expires_at > code.expires_at - RESEND_WAIT);
        if !is_early {
            codes.insert(key, (code.clone(), 0));
        }
        Ok(!is_early)
    }

    async fn take_attempt(
        &self,
        email: &Email,
        purpose: CodePurpose,
    ) -> Result<Option<StoredCode>, AppError> {
        let mut codes = self.codes.lock().unwrap();
        let Some((code, attempts)) = codes.get_mut(&(email.to_string(), purpose)) else {
            return Ok(None);
        };
        *attempts += 1;
        Ok((*attempts <= MAX_ATTEMPTS).then(|| code.clone()))
    }

    async fn consume(
        &self,
        email: &Email,
        purpose: CodePurpose,
        code_hash: &str,
    ) -> Result<bool, AppError> {
        let mut codes = self.codes.lock().unwrap();
        let key = (email.to_string(), purpose);
        let is_same = codes
            .get(&key)
            .is_some_and(|(code, _)| code.code_hash == code_hash);
        Ok(is_same && codes.remove(&key).is_some())
    }
}

#[async_trait]
impl SessionRepository for FakeAccounts {
    async fn create(&self, session: &Session) -> Result<(), AppError> {
        self.sessions.lock().unwrap().push(session.clone());
        Ok(())
    }

    async fn find(&self, id_hash: &str) -> Result<Option<(Session, User)>, AppError> {
        let sessions = self.sessions.lock().unwrap();
        let session = sessions.iter().find(|session| session.id_hash == id_hash);
        let users = self.users.lock().unwrap();
        Ok(session.and_then(|session| {
            let row = users.iter().find(|row| row.user.id == session.user_id)?;
            Some((session.clone(), row.user.clone()))
        }))
    }

    async fn extend(&self, id_hash: &str, expires_at: OffsetDateTime) -> Result<(), AppError> {
        let mut sessions = self.sessions.lock().unwrap();
        for session in sessions
            .iter_mut()
            .filter(|session| session.id_hash == id_hash)
        {
            session.expires_at = expires_at;
        }
        Ok(())
    }

    async fn delete(&self, id_hash: &str) -> Result<(), AppError> {
        self.sessions
            .lock()
            .unwrap()
            .retain(|session| session.id_hash != id_hash);
        Ok(())
    }
}

/// Counts its work, because the time of a hash must not depend on the account.
#[derive(Default)]
pub(crate) struct FakeHasher {
    pub(crate) runs: AtomicU32,
}

#[async_trait]
impl PasswordHasher for FakeHasher {
    async fn hash(&self, password: &Password) -> Result<String, AppError> {
        self.runs.fetch_add(1, Ordering::Relaxed);
        Ok(format!("hashed {}", password.expose()))
    }

    async fn verify(&self, password: &Password, hash: &str) -> Result<bool, AppError> {
        Ok(self.hash(password).await? == hash)
    }
}

/// `100001`, `100002` and so on for codes, `token-1` and so on for tokens.
#[derive(Default)]
pub(crate) struct FakeSecrets(AtomicU32);

impl FakeSecrets {
    fn next(&self) -> u32 {
        self.0.fetch_add(1, Ordering::Relaxed) + 1
    }
}

impl SecretGenerator for FakeSecrets {
    fn new_code(&self) -> SecretString {
        (100_000 + self.next()).to_string().into()
    }

    fn new_token(&self) -> SecretString {
        format!("token-{}", self.next()).into()
    }

    fn digest(&self, secret: &SecretString) -> String {
        format!("digest of {}", secret.expose_secret())
    }
}

/// Keeps what was sent.
#[derive(Default)]
pub(crate) struct FakeInbox(Mutex<Vec<(String, EmailMessage)>>);

impl FakeInbox {
    pub(crate) fn count(&self) -> usize {
        self.0.lock().unwrap().len()
    }

    /// The code in the newest mail to `email`.
    pub(crate) fn code_for(&self, email: &str) -> SecretString {
        let mails = self.0.lock().unwrap();
        let (_, mail) = mails.iter().rev().find(|(to, _)| to == email).unwrap();
        mail.text.expose_secret().rsplit(' ').next().unwrap().into()
    }
}

#[async_trait]
impl EmailSender for FakeInbox {
    async fn send(&self, to: &Email, message: &EmailMessage) -> Result<(), AppError> {
        self.0
            .lock()
            .unwrap()
            .push((to.to_string(), message.clone()));
        Ok(())
    }
}

/// A provider where one person is signed in.
pub(crate) struct FakeProvider(pub(crate) SocialIdentity);

#[async_trait]
impl SocialProvider for FakeProvider {
    fn authorize_url(&self, state: &SecretString, _: &SecretString) -> Url {
        let address = format!("https://provider.example/?state={}", state.expose_secret());
        Url::parse(&address).unwrap()
    }

    async fn fetch_identity(
        &self,
        _: SecretString,
        _: SecretString,
    ) -> Result<SocialIdentity, AppError> {
        Ok(self.0.clone())
    }
}
