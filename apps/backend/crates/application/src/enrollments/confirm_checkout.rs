//! Gives access when the learner comes back from paying.

use std::sync::Arc;

use backend_domain::{
    actor::Actor,
    enrollments::{
        checkout::Activation,
        errors::{checkout_not_yours, enrollment_not_found},
        ports::PaymentGateway,
    },
    error::AppError,
};

use crate::enrollments::CheckoutActivator;

/// Confirms checkouts for learners, who should not wait for the provider's message.
pub struct ConfirmCheckout {
    payments: Arc<dyn PaymentGateway>,
    activator: CheckoutActivator,
}

impl ConfirmCheckout {
    /// Needs the payment provider and the way to give access.
    pub fn new(payments: Arc<dyn PaymentGateway>, activator: CheckoutActivator) -> Self {
        Self {
            payments,
            activator,
        }
    }

    /// Asks the provider about the checkout and gives access. Doing it twice is fine.
    ///
    /// # Errors
    ///
    /// `CHECKOUT_NOT_FOUND`, `CHECKOUT_NOT_YOURS`, `CHECKOUT_NOT_PAID`, `CHECKOUT_INVALID`,
    /// `ENROLLMENT_NOT_FOUND` or `PAYMENT_UNAVAILABLE`.
    pub async fn execute(&self, actor: &Actor, checkout_id: &str) -> Result<(), AppError> {
        let checkout = self.payments.get_checkout(checkout_id).await?;
        if checkout
            .user_id
            .as_ref()
            .is_some_and(|owner| *owner != actor.user_id)
        {
            return Err(checkout_not_yours());
        }
        let paid = checkout.into_paid()?;
        if !self.activator.is_from_customer(&paid).await? {
            return Err(checkout_not_yours());
        }
        match self.activator.activate(&paid).await? {
            Activation::Missing | Activation::TakenAway => Err(enrollment_not_found()),
            Activation::Activated | Activation::AlreadyActive | Activation::PaidTwice => Ok(()),
        }
    }
}
