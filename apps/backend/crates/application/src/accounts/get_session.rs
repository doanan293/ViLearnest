//! Finds out who is asking.

use std::sync::Arc;

use backend_domain::{
    accounts::{
        ports::{SecretGenerator, SessionRepository},
        session::Session,
        user::User,
    },
    error::AppError,
    ports::Clock,
};
use secrecy::SecretString;
use time::OffsetDateTime;

/// A session that still works.
#[derive(Clone, Debug)]
pub struct ActiveSession {
    /// Who is signed in.
    pub user: User,
    /// When it ends, which this request may have moved.
    pub expires_at: OffsetDateTime,
}

/// Reads the session behind a token.
pub struct GetSession {
    sessions: Arc<dyn SessionRepository>,
    secrets: Arc<dyn SecretGenerator>,
    clock: Arc<dyn Clock>,
}

impl GetSession {
    /// Needs the stored sessions, the way their tokens are hashed and the time.
    pub fn new(
        sessions: Arc<dyn SessionRepository>,
        secrets: Arc<dyn SecretGenerator>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            sessions,
            secrets,
            clock,
        }
    }

    /// Returns the user, or nothing when the session is unknown or over or the user is banned.
    ///
    /// # Errors
    ///
    /// When the sessions cannot be read.
    pub async fn execute(&self, token: &SecretString) -> Result<Option<ActiveSession>, AppError> {
        let now = self.clock.now();
        let id_hash = self.secrets.digest(token);
        let Some((session, user)) = self.sessions.find(&id_hash).await? else {
            return Ok(None);
        };
        if session.is_expired(now) || user.is_banned(now) {
            return Ok(None);
        }
        if !session.should_extend(now) {
            return Ok(Some(ActiveSession {
                user,
                expires_at: session.expires_at,
            }));
        }
        let expires_at = Session::end_from(now);
        self.sessions.extend(&id_hash, expires_at).await?;
        Ok(Some(ActiveSession { user, expires_at }))
    }
}
