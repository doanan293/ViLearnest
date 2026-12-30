//! Enrollments and a payment provider in memory.

use std::sync::Mutex;

use async_trait::async_trait;
use backend_domain::{
    enrollments::{
        checkout::{
            Activation, Checkout, CheckoutRequest, PaidCheckout, PaymentEvent, UnusedPayment,
        },
        enrollment::{EnrolledCourse, Enrollment, EnrollmentStatus},
        errors::{checkout_not_found, payment_unavailable},
        ports::{CustomerRepository, EnrollmentRepository, PaymentAlerts, PaymentGateway},
    },
    error::AppError,
    ids::{CourseId, EnrollmentId, UserId},
};
use url::Url;

/// The enrollments of one learner, each with the checkout that paid for it.
#[derive(Default)]
pub(crate) struct FakeEnrollments {
    pub(crate) rows: Mutex<Vec<(Enrollment, Option<String>)>>,
    pub(crate) price_id: Mutex<Option<String>>,
    customer: Mutex<Option<String>>,
}

impl FakeEnrollments {
    fn write(&self, user: &UserId, course: &CourseId, amount: i64, status: EnrollmentStatus) {
        let mut rows = self.rows.lock().unwrap();
        rows.retain(|(row, _)| row.course_id != *course);
        let enrollment = Enrollment {
            id: EnrollmentId::new(format!("e-{course}")),
            user_id: user.clone(),
            course_id: course.clone(),
            amount_minor: amount,
            status,
        };
        rows.push((enrollment, None));
    }

    pub(crate) fn only(&self) -> Enrollment {
        let rows = self.rows.lock().unwrap();
        assert_eq!(rows.len(), 1);
        rows[0].0.clone()
    }
}

#[async_trait]
impl EnrollmentRepository for FakeEnrollments {
    async fn find(&self, user: &UserId, course: &CourseId) -> Result<Option<Enrollment>, AppError> {
        let rows = self.rows.lock().unwrap();
        let mut found = rows.iter().map(|(row, _)| row);
        Ok(found
            .find(|row| row.user_id == *user && row.course_id == *course)
            .cloned())
    }

    async fn start_pending(
        &self,
        user: &UserId,
        course: &CourseId,
        amount_minor: i64,
    ) -> Result<Enrollment, AppError> {
        self.write(user, course, amount_minor, EnrollmentStatus::Pending);
        Ok(EnrollmentRepository::find(self, user, course)
            .await?
            .unwrap())
    }

    async fn activate(&self, checkout: &PaidCheckout) -> Result<Activation, AppError> {
        let mut rows = self.rows.lock().unwrap();
        let Some((row, paid_by)) = rows.iter_mut().find(|(row, _)| {
            row.id == checkout.enrollment_id
                && row.user_id == checkout.user_id
                && row.course_id == checkout.course_id
        }) else {
            return Ok(Activation::Missing);
        };
        if row.status == EnrollmentStatus::Active {
            let is_same = paid_by.as_ref().is_none_or(|id| *id == checkout.id);
            return Ok(if is_same {
                Activation::AlreadyActive
            } else {
                Activation::PaidTwice
            });
        }
        row.status = EnrollmentStatus::Active;
        row.amount_minor = checkout.amount_minor;
        *paid_by = Some(checkout.id.clone());
        Ok(Activation::Activated)
    }

    async fn activate_free(&self, user: &UserId, course: &CourseId) -> Result<(), AppError> {
        self.write(user, course, 0, EnrollmentStatus::Active);
        Ok(())
    }

    async fn list_active_courses(&self, _: &UserId) -> Result<Vec<EnrolledCourse>, AppError> {
        Ok(Vec::new())
    }

    async fn stored_price_id(&self, _: &CourseId) -> Result<Option<String>, AppError> {
        Ok(self.price_id.lock().unwrap().clone())
    }
}

#[async_trait]
impl CustomerRepository for FakeEnrollments {
    async fn find(&self, _: &UserId) -> Result<Option<String>, AppError> {
        Ok(self.customer.lock().unwrap().clone())
    }

    async fn remember(&self, _: &UserId, customer_id: &str) -> Result<String, AppError> {
        Ok(self
            .customer
            .lock()
            .unwrap()
            .get_or_insert_with(|| customer_id.to_owned())
            .clone())
    }
}

/// A provider that knows one checkout, which is also what its messages are about.
#[derive(Default)]
pub(crate) struct FakeStripe {
    pub(crate) is_down: bool,
    pub(crate) checkout: Mutex<Option<Checkout>>,
    pub(crate) customers: Mutex<Vec<(String, String)>>,
    pub(crate) requests: Mutex<Vec<CheckoutRequest>>,
}

#[async_trait]
impl PaymentGateway for FakeStripe {
    async fn create_customer(
        &self,
        _: &UserId,
        email: &str,
        name: &str,
    ) -> Result<String, AppError> {
        if self.is_down {
            return Err(payment_unavailable());
        }
        self.customers
            .lock()
            .unwrap()
            .push((email.to_owned(), name.to_owned()));
        Ok("cus_1".to_owned())
    }

    async fn create_checkout(&self, request: &CheckoutRequest) -> Result<Url, AppError> {
        self.requests.lock().unwrap().push(request.clone());
        Url::parse("https://pay.example/cs_1").map_err(AppError::internal)
    }

    async fn get_checkout(&self, _: &str) -> Result<Checkout, AppError> {
        self.checkout
            .lock()
            .unwrap()
            .clone()
            .ok_or_else(checkout_not_found)
    }

    fn parse_event(&self, _: &[u8], signature: &str) -> Result<PaymentEvent, AppError> {
        if signature != "valid" {
            return Err(AppError::invalid_input("INVALID_SIGNATURE", "No"));
        }
        let checkout = self.checkout.lock().unwrap().clone();
        Ok(checkout.map_or(PaymentEvent::Ignored, PaymentEvent::CheckoutCompleted))
    }
}

/// Collects what the owner would read.
#[derive(Default)]
pub(crate) struct FakeAlerts(pub(crate) Mutex<Vec<UnusedPayment>>);

impl PaymentAlerts for FakeAlerts {
    fn unused_payment(&self, payment: &UnusedPayment) {
        self.0.lock().unwrap().push(payment.clone());
    }
}
