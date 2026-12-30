//! Gets a course: at once when it is free, else after paying.

use std::sync::Arc;

use backend_domain::{
    actor::Actor,
    courses::{
        course::{CourseOutline, CourseStatus},
        errors::course_not_found,
        ports::CourseReader,
    },
    enrollments::{
        checkout::{CheckoutRequest, real_price_id},
        enrollment::EnrollmentStatus,
        money::dollars_to_cents,
        ports::{CustomerRepository, EnrollmentRepository, PaymentGateway},
    },
    error::AppError,
    ids::{CourseId, UserId},
    locale::Locale,
    profiles::{ports::ProfileRepository, profile::user_not_found},
};
use url::Url;

/// Starts enrollments.
pub struct StartEnrollment {
    courses: Arc<dyn CourseReader>,
    enrollments: Arc<dyn EnrollmentRepository>,
    customers: Arc<dyn CustomerRepository>,
    profiles: Arc<dyn ProfileRepository>,
    payments: Arc<dyn PaymentGateway>,
}

/// What happens next.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum StartedEnrollment {
    /// Nothing: the learner has the course.
    Active,
    /// The learner pays at this address.
    Pending(Url),
}

impl StartEnrollment {
    /// Needs the stored courses, enrollments, customers and profiles, and the payment provider.
    pub fn new(
        courses: Arc<dyn CourseReader>,
        enrollments: Arc<dyn EnrollmentRepository>,
        customers: Arc<dyn CustomerRepository>,
        profiles: Arc<dyn ProfileRepository>,
        payments: Arc<dyn PaymentGateway>,
    ) -> Self {
        Self {
            courses,
            enrollments,
            customers,
            profiles,
            payments,
        }
    }

    /// Enrolls the learner, or sends them to pay. `locale` is the language of the receipt.
    ///
    /// # Errors
    ///
    /// `COURSE_NOT_FOUND`, also for courses that are not published, or `PAYMENT_UNAVAILABLE`.
    pub async fn execute(
        &self,
        actor: &Actor,
        course_id: &CourseId,
        locale: Locale,
    ) -> Result<StartedEnrollment, AppError> {
        let course = self
            .courses
            .find(course_id)
            .await?
            .filter(|outline| outline.course.details.status == CourseStatus::Published)
            .ok_or_else(course_not_found)?;
        let current = self.enrollments.find(&actor.user_id, course_id).await?;
        if current.is_some_and(|current| current.status == EnrollmentStatus::Active) {
            return Ok(StartedEnrollment::Active);
        }
        if course.course.details.price == 0 {
            self.enrollments
                .activate_free(&actor.user_id, course_id)
                .await?;
            return Ok(StartedEnrollment::Active);
        }
        self.start_checkout(&actor.user_id, &course, locale).await
    }

    async fn start_checkout(
        &self,
        user: &UserId,
        outline: &CourseOutline,
        locale: Locale,
    ) -> Result<StartedEnrollment, AppError> {
        let (course_id, details) = (&outline.course.id, &outline.course.details);
        let amount_minor = dollars_to_cents(details.price)?;
        let customer_id = self.customer(user).await?;
        let price_id = self.enrollments.stored_price_id(course_id).await?;
        let enrollment = self
            .enrollments
            .start_pending(user, course_id, amount_minor)
            .await?;
        if enrollment.status == EnrollmentStatus::Active {
            return Ok(StartedEnrollment::Active);
        }
        let request = CheckoutRequest {
            customer_id,
            price_id: price_id
                .as_deref()
                .and_then(real_price_id)
                .map(str::to_owned),
            title: details
                .title
                .pick(locale)
                .unwrap_or(&details.slug)
                .to_owned(),
            amount_minor,
            user_id: user.clone(),
            course_id: course_id.clone(),
            enrollment_id: enrollment.id,
        };
        self.payments
            .create_checkout(&request)
            .await
            .map(StartedEnrollment::Pending)
    }

    async fn customer(&self, user: &UserId) -> Result<String, AppError> {
        if let Some(id) = self.customers.find(user).await? {
            return Ok(id);
        }
        let profile = self.profiles.find(user).await?.ok_or_else(user_not_found)?;
        let id = self
            .payments
            .create_customer(user, &profile.email, &profile.name)
            .await?;
        self.customers.remember(user, &id).await
    }
}
