//! Password hashes in the format that Better Auth wrote.

use std::sync::Arc;

use async_trait::async_trait;
use backend_domain::{
    accounts::{password::Password, ports::PasswordHasher},
    error::AppError,
};
use scrypt::{Params, scrypt};
use subtle::ConstantTimeEq;
use tokio::{sync::Semaphore, task::spawn_blocking};
use unicode_normalization::UnicodeNormalization;

// Stored passwords depend on these four values. They must never change.
const LOG_N: u8 = 14;
const R: u32 = 16;
const P: u32 = 1;
const KEY_BYTES: usize = 64;
const SALT_BYTES: usize = 16;
/// Each hash needs 32 MB, so many sign-ins at once must wait.
const AT_ONCE: usize = 4;

/// Hashes with scrypt, away from the threads that serve requests.
#[derive(Clone, Debug)]
pub struct ScryptHasher {
    slots: Arc<Semaphore>,
}

impl ScryptHasher {
    /// One per process, so that its limit holds.
    #[must_use]
    pub fn new() -> Self {
        Self {
            slots: Arc::new(Semaphore::new(AT_ONCE)),
        }
    }

    async fn derive(&self, password: &Password, salt: String) -> Result<String, AppError> {
        let slot = self.slots.clone().acquire_owned().await;
        let slot = slot.map_err(AppError::internal)?;
        let password = password.clone();
        // The slot goes along: the work goes on when the visitor leaves and nobody waits for it.
        spawn_blocking(move || {
            let key = derive_key(&password, &salt);
            drop(slot);
            key
        })
        .await
        .map_err(AppError::internal)?
    }
}

impl Default for ScryptHasher {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl PasswordHasher for ScryptHasher {
    async fn hash(&self, password: &Password) -> Result<String, AppError> {
        let salt = hex::encode(rand::random::<[u8; SALT_BYTES]>());
        let key = self.derive(password, salt.clone()).await?;
        Ok(format!("{salt}:{key}"))
    }

    async fn verify(&self, password: &Password, hash: &str) -> Result<bool, AppError> {
        let Some((salt, expected)) = hash.split_once(':') else {
            return Err(AppError::internal(
                "a stored password has an unknown format",
            ));
        };
        let actual = self.derive(password, salt.to_owned()).await?;
        Ok(actual.as_bytes().ct_eq(expected.as_bytes()).into())
    }
}

/// The salt goes in as its hexadecimal text, not as the bytes behind it.
fn derive_key(password: &Password, salt: &str) -> Result<String, AppError> {
    let normalized: String = password.expose().nfkc().collect();
    let params = Params::new(LOG_N, R, P).map_err(AppError::internal)?;
    let mut key = [0; KEY_BYTES];
    scrypt(normalized.as_bytes(), salt.as_bytes(), &params, &mut key)
        .map_err(AppError::internal)?;
    Ok(hex::encode(key))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Written by Better Auth 1.6.18 for `Compat-Pass-123!`.
    const FROM_BETTER_AUTH: &str = "da3dde717e78084a5ba2c124f34e8977:8e77d31bb92286642aefc0f1ee9a9e210b34141d54a323a162e4338c3326286c7ac8ff61d02d55bd1f3b52d9e90803c0fb5386d99459e9348455f713333b36c4";

    fn password(text: &str) -> Password {
        Password::parse(text.into()).unwrap()
    }

    #[tokio::test]
    async fn accepts_a_password_that_better_auth_stored() {
        let hasher = ScryptHasher::new();
        assert!(
            hasher
                .verify(&password("Compat-Pass-123!"), FROM_BETTER_AUTH)
                .await
                .unwrap()
        );
        assert!(
            !hasher
                .verify(&password("Compat-Pass-123?"), FROM_BETTER_AUTH)
                .await
                .unwrap()
        );
    }

    #[tokio::test]
    async fn both_unicode_forms_are_the_same_password() {
        let hasher = ScryptHasher::new();
        let hash = hasher
            .hash(&password("m\u{1ead}t kh\u{1ea9}u"))
            .await
            .unwrap();
        let decomposed = password("ma\u{323}\u{302}t kha\u{302}\u{309}u");
        assert!(hasher.verify(&decomposed, &hash).await.unwrap());
    }

    #[tokio::test]
    async fn the_same_password_gets_another_salt_each_time() {
        let hasher = ScryptHasher::new();
        let password = password("correct horse");
        assert_ne!(
            hasher.hash(&password).await.unwrap(),
            hasher.hash(&password).await.unwrap()
        );
    }

    #[tokio::test]
    async fn a_visitor_who_leaves_does_not_make_room_for_more_work() {
        let hasher = ScryptHasher::new();
        let password = password("correct horse");
        let mut hash = hasher.hash(&password);
        tokio::select! {
            biased;
            _ = &mut hash => panic!("the hash was ready at once"),
            () = std::future::ready(()) => {}
        }
        drop(hash);
        assert_eq!(hasher.slots.available_permits(), AT_ONCE - 1);
    }

    #[tokio::test]
    async fn an_unknown_format_is_an_error() {
        assert!(
            ScryptHasher::new()
                .verify(&password("correct horse"), "plain")
                .await
                .is_err()
        );
    }
}
