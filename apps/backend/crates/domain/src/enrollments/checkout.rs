//! Payments, in words that fit any provider.

use crate::{
    error::AppError,
    ids::{CourseId, EnrollmentId, UserId},
};

/// Days after which nobody pays for a checkout any more. The page lasts a day, but a bank transfer
/// that was started there can take two weeks.
pub const LONGEST_PAYMENT_DAYS: i32 = 14;

/// What a learner is about to pay.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CheckoutRequest {
    /// The learner at the provider.
    pub customer_id: String,
    /// The price at the provider, for courses that have one there.
    pub price_id: Option<String>,
    /// What the provider shows, when there is no `price_id`.
    pub title: String,
    /// The price in cents, when there is no `price_id`.
    pub amount_minor: i64,
    /// Who pays.
    pub user_id: UserId,
    /// For which course.
    pub course_id: CourseId,
    /// Becomes active afterwards.
    pub enrollment_id: EnrollmentId,
}

/// A checkout as the provider reports it. We wrote the ids into it when we made it.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Checkout {
    /// Its id at the provider.
    pub id: String,
    /// Whether the money has arrived.
    pub is_paid: bool,
    /// How much, in cents.
    pub amount_minor: Option<i64>,
    /// The learner at the provider.
    pub customer_id: Option<String>,
    /// Who pays.
    pub user_id: Option<UserId>,
    /// For which course.
    pub course_id: Option<CourseId>,
    /// Becomes active afterwards.
    pub enrollment_id: Option<EnrollmentId>,
}

/// A paid checkout with everything that is needed to give access.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PaidCheckout {
    /// Its id at the provider.
    pub id: String,
    /// How much, in cents.
    pub amount_minor: i64,
    /// The learner at the provider.
    pub customer_id: String,
    /// Who paid.
    pub user_id: UserId,
    /// For which course.
    pub course_id: CourseId,
    /// Becomes active.
    pub enrollment_id: EnrollmentId,
}

impl Checkout {
    /// Checks that the checkout is paid and one of ours.
    ///
    /// # Errors
    ///
    /// `CHECKOUT_NOT_PAID` or `CHECKOUT_INVALID`.
    pub fn into_paid(self) -> Result<PaidCheckout, AppError> {
        if !self.is_paid {
            let detail = "This checkout is not paid";
            return Err(AppError::invalid_input("CHECKOUT_NOT_PAID", detail));
        }
        let id = self.id.clone();
        self.complete().ok_or_else(|| {
            let detail = format!("The checkout {id} was not made for a course");
            AppError::invalid_input("CHECKOUT_INVALID", detail)
        })
    }

    fn complete(self) -> Option<PaidCheckout> {
        Some(PaidCheckout {
            id: self.id,
            amount_minor: self.amount_minor?,
            customer_id: self.customer_id?,
            user_id: self.user_id?,
            course_id: self.course_id?,
            enrollment_id: self.enrollment_id?,
        })
    }
}

/// What a paid checkout did.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Activation {
    /// The learner has the course now.
    Activated,
    /// This checkout had already given access. Providers report a payment more than once.
    AlreadyActive,
    /// Another checkout had already given access.
    PaidTwice,
    /// This learner has no such enrollment for this course.
    Missing,
}

/// News from the provider.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PaymentEvent {
    /// A learner went through a checkout.
    CheckoutCompleted(Checkout),
    /// Nothing for us.
    Ignored,
}

/// A payment that gave nothing in return. A person has to look at it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UnusedPayment {
    /// The checkout at the provider.
    pub checkout_id: String,
    /// The learner at the provider.
    pub customer_id: Option<String>,
    /// Why it gave nothing.
    pub reason: UnusedReason,
}

/// Why a payment gave nothing.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum UnusedReason {
    /// The learner already had the course.
    PaidTwice,
    /// The enrollment, the course or the learner is gone.
    EnrollmentMissing,
    /// It does not say what it was for, or names another learner than the provider does.
    NotOurs,
}

/// The price of a course at the provider, if the stored text is one and not a placeholder.
#[must_use]
pub fn real_price_id(stored: &str) -> Option<&str> {
    Some(stored).filter(|id| id.starts_with("price_"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn checkout() -> Checkout {
        Checkout {
            id: "cs_1".to_owned(),
            is_paid: true,
            amount_minor: Some(4900),
            customer_id: Some("cus_1".to_owned()),
            user_id: Some(UserId::new("u")),
            course_id: Some(CourseId::new("c")),
            enrollment_id: Some(EnrollmentId::new("e")),
        }
    }

    #[test]
    fn only_a_complete_paid_checkout_counts() {
        assert_eq!(checkout().into_paid().unwrap().amount_minor, 4900);
        let unpaid = Checkout {
            is_paid: false,
            ..checkout()
        };
        assert_eq!(unpaid.into_paid().unwrap_err().code, "CHECKOUT_NOT_PAID");
        for incomplete in [
            Checkout {
                amount_minor: None,
                ..checkout()
            },
            Checkout {
                customer_id: None,
                ..checkout()
            },
            Checkout {
                user_id: None,
                ..checkout()
            },
            Checkout {
                course_id: None,
                ..checkout()
            },
            Checkout {
                enrollment_id: None,
                ..checkout()
            },
        ] {
            assert_eq!(incomplete.into_paid().unwrap_err().code, "CHECKOUT_INVALID");
        }
    }

    #[test]
    fn a_placeholder_is_not_a_price() {
        assert_eq!(real_price_id("price_1"), Some("price_1"));
        assert_eq!(real_price_id("mock-price-id-rust"), None);
    }
}
