//! Prices are whole dollars. Everything else is cents.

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
}
