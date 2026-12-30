//! Signing in with an account from somewhere else.

use crate::accounts::{email::Email, user::MAX_NAME_LENGTH};

/// A service that vouches for a user.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum ProviderName {
    /// Google.
    Google,
    /// GitHub.
    GitHub,
}

impl ProviderName {
    /// The name in the database and in callback addresses.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Google => "google",
            Self::GitHub => "github",
        }
    }
}

/// What a provider says about the person who signed in there.
#[derive(Clone, Debug)]
pub struct SocialIdentity {
    /// Who says it.
    pub provider: ProviderName,
    /// The person's id there. It never changes, unlike the address.
    pub account_id: String,
    /// Their address, but only if the provider checked that it is theirs.
    pub verified_email: Option<Email>,
    /// Their name there, which may be empty.
    pub name: String,
    /// Address of their picture.
    pub image: Option<String>,
}

impl SocialIdentity {
    /// A name for a new account: the one from the provider, or the first part of the address.
    #[must_use]
    pub fn display_name(&self, email: &Email) -> String {
        let name = self.name.trim();
        let name = if name.is_empty() {
            email.as_str().split('@').next().unwrap_or_default()
        } else {
            name
        };
        name.chars().take(MAX_NAME_LENGTH).collect()
    }
}
