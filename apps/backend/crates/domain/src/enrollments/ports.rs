//! What the enrollment rules need from the outside.

use async_trait::async_trait;
use url::Url;

use super::{
    checkout::{Activation, Checkout, CheckoutRequest, PaidCheckout, PaymentEvent, UnusedPayment},
    enrollment::{EnrolledCourse, Enrollment},
};
use crate::{
    error::AppError,
    ids::{CourseId, UserId},
};

/// Keeps enrollments.
#[async_trait]
pub trait EnrollmentRepository: Send + Sync {
    /// The enrollment of this learner in this course.
    async fn find(&self, user: &UserId, course: &CourseId) -> Result<Option<Enrollment>, AppError>;

    /// Starts or restarts an enrollment. An active one stays as it is and is returned.
    async fn start_pending(
        &self,
        user: &UserId,
        course: &CourseId,
        amount_minor: i64,
    ) -> Result<Enrollment, AppError>;

    /// Gives access for a payment. Repeating it is safe, also at the same time.
    async fn activate(&self, checkout: &PaidCheckout) -> Result<Activation, AppError>;

    /// Gives access to a free course.
    async fn activate_free(&self, user: &UserId, course: &CourseId) -> Result<(), AppError>;

    /// The courses that the learner has.
    async fn list_active_courses(&self, user: &UserId) -> Result<Vec<EnrolledCourse>, AppError>;

    /// What is stored as the price of a course at the provider.
    async fn stored_price_id(&self, course: &CourseId) -> Result<Option<String>, AppError>;
}

/// Remembers who a learner is at the payment provider.
#[async_trait]
pub trait CustomerRepository: Send + Sync {
    /// The learner's id there.
    async fn find(&self, user: &UserId) -> Result<Option<String>, AppError>;

    /// Stores the id unless there is one, and returns the one that is stored.
    async fn remember(&self, user: &UserId, customer_id: &str) -> Result<String, AppError>;
}

/// Takes money.
#[async_trait]
pub trait PaymentGateway: Send + Sync {
    /// Makes the learner known and returns their id.
    async fn create_customer(
        &self,
        user: &UserId,
        email: &str,
        name: &str,
    ) -> Result<String, AppError>;

    /// Makes a page where the learner can pay.
    async fn create_checkout(&self, request: &CheckoutRequest) -> Result<Url, AppError>;

    /// Reads a checkout. Fails with `CHECKOUT_NOT_FOUND` when there is none.
    async fn get_checkout(&self, id: &str) -> Result<Checkout, AppError>;

    /// Reads a message that claims to come from the provider.
    ///
    /// # Errors
    ///
    /// `INVALID_SIGNATURE` when it does not, `INVALID_EVENT` when it makes no sense.
    fn parse_event(&self, body: &[u8], signature: &str) -> Result<PaymentEvent, AppError>;
}

/// Tells the owner about payments that need a person.
pub trait PaymentAlerts: Send + Sync {
    /// Somebody paid and got nothing for it.
    fn unused_payment(&self, payment: &UnusedPayment);
}
