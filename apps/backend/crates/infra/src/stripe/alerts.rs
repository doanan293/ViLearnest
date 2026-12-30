//! Payments that need a person.

use backend_domain::enrollments::{checkout::UnusedPayment, ports::PaymentAlerts};

/// Writes them to the log as errors, with the ids to look for in Stripe.
#[derive(Clone, Copy, Debug)]
pub struct LogAlerts;

impl PaymentAlerts for LogAlerts {
    fn unused_payment(&self, payment: &UnusedPayment) {
        tracing::error!(
            checkout_id = payment.checkout_id,
            customer_id = payment.customer_id,
            reason = ?payment.reason,
            "somebody paid and got nothing: refund the payment in Stripe"
        );
    }
}
