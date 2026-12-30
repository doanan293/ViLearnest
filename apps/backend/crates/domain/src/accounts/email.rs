//! Email addresses.

use std::fmt;

use crate::error::AppError;

/// Longest address that mail servers accept.
const MAX_LENGTH: usize = 254;

/// An address in the one form that the database knows: trimmed and in lower case.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Email(String);

impl Email {
    /// Reads what somebody typed. Whether the address works shows only when a mail arrives.
    ///
    /// # Errors
    ///
    /// `INVALID_EMAIL` when it cannot be an address.
    pub fn parse(input: &str) -> Result<Self, AppError> {
        let email = input.trim().to_lowercase();
        if looks_like_an_address(&email) {
            Ok(Self(email))
        } else {
            Err(AppError::invalid_input(
                "INVALID_EMAIL",
                "This is not an email address",
            ))
        }
    }

    /// The address as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Whether the address belongs to `example.com`, which is reserved for tests.
    #[must_use]
    pub fn is_example(&self) -> bool {
        self.0.ends_with("@example.com")
    }
}

impl fmt::Display for Email {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

fn looks_like_an_address(email: &str) -> bool {
    let is_clean = !email.chars().any(|letter| {
        letter.is_whitespace() || letter.is_control() || "<>()[],;:\\\"".contains(letter)
    });
    let has_parts = email.split_once('@').is_some_and(|(name, host)| {
        !name.is_empty()
            && !host.contains('@')
            && host.contains('.')
            && host.split('.').all(|part| !part.is_empty())
    });
    is_clean && has_parts && email.len() <= MAX_LENGTH
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn is_trimmed_and_lowercased() {
        assert_eq!(
            Email::parse("  An@Example.COM ").unwrap().as_str(),
            "an@example.com"
        );
    }

    #[test]
    fn refuses_what_is_not_an_address() {
        for input in [
            "",
            "an",
            "an@",
            "@b.co",
            "a@b",
            "a@b@c.co",
            "a b@c.co",
            "a@b.co\r\nBcc:x@y.z",
            "a@.co",
            "<a@b.co>",
        ] {
            assert_eq!(
                Email::parse(input).unwrap_err().code,
                "INVALID_EMAIL",
                "{input}"
            );
        }
        assert!(Email::parse(&format!("{}@b.co", "a".repeat(MAX_LENGTH))).is_err());
    }
}
