//! Errors that several payment rules share.

use crate::error::AppError;

/// The payment provider does not answer, or refuses us.
#[must_use]
pub fn payment_unavailable() -> AppError {
    AppError::unavailable("PAYMENT_UNAVAILABLE", "Paying does not work right now")
}

/// No such checkout.
#[must_use]
pub fn checkout_not_found() -> AppError {
    AppError::not_found("CHECKOUT_NOT_FOUND", "Checkout not found")
}

/// The checkout belongs to somebody else.
#[must_use]
pub fn checkout_not_yours() -> AppError {
    AppError::forbidden("CHECKOUT_NOT_YOURS", "This checkout is not yours")
}

/// The checkout was for something that is gone.
#[must_use]
pub fn enrollment_not_found() -> AppError {
    AppError::not_found("ENROLLMENT_NOT_FOUND", "Enrollment not found")
}
