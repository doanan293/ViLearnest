//! Getting courses, free or paid.

pub mod check_enrollment;
pub mod confirm_checkout;
pub mod handle_payment_event;
pub mod list_enrolled_courses;
pub mod start_enrollment;

use std::sync::Arc;

use backend_domain::{
    enrollments::{
        checkout::{Activation, PaidCheckout, UnusedPayment, UnusedReason},
        ports::{CustomerRepository, EnrollmentRepository, PaymentAlerts},
    },
    error::AppError,
};

/// Gives access for paid checkouts, whether the learner or the provider reports them.
#[derive(Clone)]
pub struct CheckoutActivator {
    enrollments: Arc<dyn EnrollmentRepository>,
    customers: Arc<dyn CustomerRepository>,
    alerts: Arc<dyn PaymentAlerts>,
}

impl CheckoutActivator {
    /// Needs the stored enrollments, who is who at the provider, and a way to reach the owner.
    pub fn new(
        enrollments: Arc<dyn EnrollmentRepository>,
        customers: Arc<dyn CustomerRepository>,
        alerts: Arc<dyn PaymentAlerts>,
    ) -> Self {
        Self {
            enrollments,
            customers,
            alerts,
        }
    }

    /// Whether the learner in the checkout is the customer who paid.
    async fn is_from_customer(&self, paid: &PaidCheckout) -> Result<bool, AppError> {
        let customer = self.customers.find(&paid.user_id).await?;
        Ok(customer.as_ref() == Some(&paid.customer_id))
    }

    /// Gives access, and tells the owner when the money bought nothing.
    async fn activate(&self, paid: &PaidCheckout) -> Result<Activation, AppError> {
        let activation = self.enrollments.activate(paid).await?;
        let customer = Some(paid.customer_id.clone());
        match activation {
            Activation::Activated | Activation::AlreadyActive | Activation::TakenAway => {}
            Activation::PaidTwice => self.alert(&paid.id, customer, UnusedReason::PaidTwice),
            Activation::Missing => self.alert(&paid.id, customer, UnusedReason::EnrollmentMissing),
        }
        Ok(activation)
    }

    fn alert(&self, checkout_id: &str, customer_id: Option<String>, reason: UnusedReason) {
        self.alerts.unused_payment(&UnusedPayment {
            checkout_id: checkout_id.to_owned(),
            customer_id,
            reason,
        });
    }
}
