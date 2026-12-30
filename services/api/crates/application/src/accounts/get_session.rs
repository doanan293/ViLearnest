//! Finds out who is asking.

use std::sync::Arc;

use api_domain::{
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
    /// The new end, when it was moved. The cookie must then be sent again.
    pub extended_until: Option<OffsetDateTime>,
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
        let extended_until = session.should_extend(now).then(|| Session::end_from(now));
        if let Some(expires_at) = extended_until {
            self.sessions.extend(&id_hash, expires_at).await?;
        }
        Ok(Some(ActiveSession {
            user,
            extended_until,
        }))
    }
}
