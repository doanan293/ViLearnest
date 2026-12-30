//! Passwords as people type them.

use secrecy::{ExposeSecret, SecretString};

use crate::error::AppError;

/// Fewest characters.
pub const MIN_LENGTH: usize = 8;
/// Most characters.
pub const MAX_LENGTH: usize = 128;

/// A password of an accepted length. Its text never appears in logs.
#[derive(Clone, Debug)]
pub struct Password(SecretString);

impl Password {
    /// Checks the length, in characters.
    ///
    /// # Errors
    ///
    /// `INVALID_PASSWORD` when it is too short or too long.
    pub fn parse(input: SecretString) -> Result<Self, AppError> {
        if (MIN_LENGTH..=MAX_LENGTH).contains(&input.expose_secret().chars().count()) {
            Ok(Self(input))
        } else {
            Err(AppError::invalid_input(
                "INVALID_PASSWORD",
                format!("A password has {MIN_LENGTH} to {MAX_LENGTH} characters"),
            ))
        }
    }

    /// The text, for hashing only.
    #[must_use]
    pub fn expose(&self) -> &str {
        self.0.expose_secret()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_length_is_counted_in_characters() {
        for (length, accepted) in [(7, false), (8, true), (128, true), (129, false)] {
            let password = Password::parse("ấ".repeat(length).into());
            assert_eq!(password.is_ok(), accepted, "{length}");
        }
    }

    #[test]
    fn debug_output_hides_the_text() {
        let password = Password::parse("hunter2-hunter2".into()).unwrap();
        assert!(!format!("{password:?}").contains("hunter2"));
    }
}
