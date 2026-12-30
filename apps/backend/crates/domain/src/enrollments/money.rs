//! Prices are whole dollars. Everything else is cents.

use super::enrollment::EnrollmentStatus;
use crate::error::AppError;

const CENTS_IN_A_DOLLAR: i32 = 100;

/// The price of a course in cents.
///
/// # Errors
///
/// `INVALID_PRICE` when it is negative.
pub fn dollars_to_cents(dollars: i32) -> Result<i64, AppError> {
    if dollars < 0 {
        let detail = "A price cannot be negative";
        return Err(AppError::invalid_input("INVALID_PRICE", detail));
    }
    Ok(i64::from(dollars) * i64::from(CENTS_IN_A_DOLLAR))
}

/// Reads the column `Enrollment.amount`, which holds cents once the enrollment is active, and
/// dollars before.
#[must_use]
pub fn stored_amount_to_cents(amount: i32, status: EnrollmentStatus) -> i64 {
    match status {
        EnrollmentStatus::Active => i64::from(amount),
        EnrollmentStatus::Pending | EnrollmentStatus::Cancelled => {
            i64::from(amount) * i64::from(CENTS_IN_A_DOLLAR)
        }
    }
}

/// The opposite of `stored_amount_to_cents`.
#[must_use]
pub fn cents_to_stored_amount(cents: i64, status: EnrollmentStatus) -> i64 {
    match status {
        EnrollmentStatus::Active => cents,
        EnrollmentStatus::Pending | EnrollmentStatus::Cancelled => {
            cents / i64::from(CENTS_IN_A_DOLLAR)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prices_become_cents() {
        assert_eq!(dollars_to_cents(99).unwrap(), 9900);
        assert_eq!(dollars_to_cents(0).unwrap(), 0);
        assert_eq!(dollars_to_cents(i32::MAX).unwrap(), 214_748_364_700);
        assert_eq!(dollars_to_cents(-1).unwrap_err().code, "INVALID_PRICE");
    }

    #[test]
    fn a_stored_amount_depends_on_the_status() {
        for (amount, status) in [
            (99, EnrollmentStatus::Pending),
            (9900, EnrollmentStatus::Active),
            (99, EnrollmentStatus::Cancelled),
        ] {
            assert_eq!(stored_amount_to_cents(amount, status), 9900, "{status:?}");
            assert_eq!(cents_to_stored_amount(9900, status), i64::from(amount));
        }
    }
}
