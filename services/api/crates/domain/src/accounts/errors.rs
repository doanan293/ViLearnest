//! Errors that several account rules share.

use crate::error::AppError;

/// Wrong email or password. It never says which one.
#[must_use]
pub fn invalid_credentials() -> AppError {
    AppError::unauthenticated("INVALID_CREDENTIALS", "The email or the password is wrong")
}

/// Wrong, used, expired or exhausted code. It never says which, as that would reveal accounts.
#[must_use]
pub fn invalid_code() -> AppError {
    AppError::invalid_input("INVALID_CODE", "The code is wrong or no longer valid")
}

/// The password is right, but the address was never confirmed.
#[must_use]
pub fn email_not_verified() -> AppError {
    AppError::forbidden("EMAIL_NOT_VERIFIED", "Confirm your email address first")
}

/// An admin banned the user.
#[must_use]
pub fn user_banned() -> AppError {
    AppError::forbidden("USER_BANNED", "This account is banned")
}
