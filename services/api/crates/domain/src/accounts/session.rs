//! How long somebody stays signed in.

use secrecy::SecretString;
use time::{Duration, OffsetDateTime};

use crate::ids::UserId;

const LIFETIME: Duration = Duration::days(7);
const EXTEND_AFTER: Duration = Duration::days(1);

/// A stored session. The token itself is not known here, only its hash.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Session {
    /// Hash of the token in the cookie.
    pub id_hash: String,
    /// Who is signed in.
    pub user_id: UserId,
    /// When it ends unless it is used before.
    pub expires_at: OffsetDateTime,
}

/// What the browser gets after signing in.
#[derive(Clone, Debug)]
pub struct NewSession {
    /// Goes into the cookie and nowhere else.
    pub token: SecretString,
    /// When the cookie ends.
    pub expires_at: OffsetDateTime,
}

impl Session {
    /// The end of a session that is started or extended at `now`.
    #[must_use]
    pub fn end_from(now: OffsetDateTime) -> OffsetDateTime {
        now + LIFETIME
    }

    /// Whether the session has ended.
    #[must_use]
    pub fn is_expired(&self, now: OffsetDateTime) -> bool {
        self.expires_at <= now
    }

    /// Whether it is time to move the end. Not at every request, to save writes.
    #[must_use]
    pub fn should_extend(&self, now: OffsetDateTime) -> bool {
        self.expires_at - now <= LIFETIME - EXTEND_AFTER
    }
}
