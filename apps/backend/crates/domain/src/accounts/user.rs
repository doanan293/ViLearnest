//! A person with an account.

use time::OffsetDateTime;

use crate::{
    accounts::email::Email,
    actor::{Actor, Role},
    error::AppError,
    ids::UserId,
};

/// Longest name, in characters.
pub const MAX_NAME_LENGTH: usize = 100;

/// A user as the account rules see them.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct User {
    /// The user's id.
    pub id: UserId,
    /// The name others see.
    pub name: String,
    /// The address they sign in with.
    pub email: Email,
    /// Whether they proved that the address is theirs.
    pub is_email_verified: bool,
    /// Storage key or address of their picture.
    pub image: Option<String>,
    /// What they may do.
    pub role: Role,
    /// Set while an admin keeps them out.
    pub ban: Option<Ban>,
}

/// Keeps a user out.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Ban {
    /// The end, or nothing for a ban without an end.
    pub until: Option<OffsetDateTime>,
}

impl User {
    /// Whether the user is kept out at `now`.
    #[must_use]
    pub fn is_banned(&self, now: OffsetDateTime) -> bool {
        self.ban
            .is_some_and(|ban| ban.until.is_none_or(|until| until > now))
    }

    /// The user as somebody who asks for something.
    #[must_use]
    pub fn as_actor(&self) -> Actor {
        Actor {
            user_id: self.id.clone(),
            role: self.role,
        }
    }
}

/// Checks a name that somebody typed and removes the spaces around it.
///
/// # Errors
///
/// `INVALID_NAME` when it is empty or too long.
pub fn parse_name(input: &str) -> Result<String, AppError> {
    let name = input.trim();
    if name.is_empty() || name.chars().count() > MAX_NAME_LENGTH {
        return Err(AppError::invalid_input(
            "INVALID_NAME",
            format!("A name has 1 to {MAX_NAME_LENGTH} characters"),
        ));
    }
    Ok(name.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_is_trimmed_and_has_a_limit() {
        assert_eq!(parse_name("  An ").unwrap(), "An");
        for input in ["", "   ", &"a".repeat(MAX_NAME_LENGTH + 1)] {
            assert_eq!(parse_name(input).unwrap_err().code, "INVALID_NAME");
        }
    }
}
