//! Gives access when the provider says that somebody paid.

use std::sync::Arc;

use backend_domain::{
    enrollments::{
        checkout::{PaymentEvent, UnusedReason},
        ports::PaymentGateway,
    },
    error::AppError,
};

use crate::enrollments::CheckoutActivator;

/// Handles messages from the payment provider.
pub struct HandlePaymentEvent {
    payments: Arc<dyn PaymentGateway>,
    activator: CheckoutActivator,
}

impl HandlePaymentEvent {
    /// Needs the payment provider and the way to give access.
    pub fn new(payments: Arc<dyn PaymentGateway>, activator: CheckoutActivator) -> Self {
        Self {
            payments,
            activator,
        }
    }

    /// Handles one message. A payment that cannot be used goes to the owner and is not an error,
    /// because sending the message again would not help.
    ///
    /// # Errors
    ///
    /// `INVALID_SIGNATURE`, `INVALID_EVENT`, or a failure on our side that may pass.
    pub async fn execute(&self, body: &[u8], signature: &str) -> Result<(), AppError> {
        let PaymentEvent::CheckoutCompleted(checkout) =
            self.payments.parse_event(body, signature)?
        else {
            return Ok(());
        };
        if !checkout.is_paid {
            return Ok(());
        }
        let (id, customer) = (checkout.id.clone(), checkout.customer_id.clone());
        match checkout.into_paid() {
            Ok(paid) if self.activator.is_from_customer(&paid).await? => {
                self.activator.activate(&paid).await?;
            }
            _ => self.activator.alert(&id, customer, UnusedReason::NotOurs),
        }
        Ok(())
    }
}
