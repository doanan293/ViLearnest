//! Getting courses, free or paid.

use std::sync::Arc;

use backend_application::enrollments::{
    CheckoutActivator,
    check_enrollment::CheckEnrollment,
    confirm_checkout::ConfirmCheckout,
    handle_payment_event::HandlePaymentEvent,
    start_enrollment::{StartEnrollment, StartedEnrollment},
};
use backend_domain::{
    actor::{Actor, Role},
    courses::course::{CourseDraft, CourseStatus},
    enrollments::{
        checkout::{Checkout, UnusedReason},
        enrollment::EnrollmentStatus,
    },
    error::AppError,
    ids::{CourseId, EnrollmentId, UserId},
    locale::Locale,
};

use crate::{
    courses::{Studio, actor, draft},
    fakes::{
        payments::{FakeAlerts, FakeEnrollments, FakeStripe},
        profiles::FakeProfiles,
    },
};

/// A learner `an`, a course for 99 dollars, and a payment provider.
struct Shop {
    studio: Studio,
    course: CourseId,
    enrollments: Arc<FakeEnrollments>,
    stripe: Arc<FakeStripe>,
    alerts: Arc<FakeAlerts>,
    learner: Actor,
}

impl Shop {
    async fn new() -> Self {
        Self::with(draft("rust", CourseStatus::Published)).await
    }

    async fn with(draft: CourseDraft) -> Self {
        let studio = Studio::new();
        let course = studio.create(draft).await.unwrap().course.id;
        Self {
            studio,
            course,
            enrollments: Arc::default(),
            stripe: Arc::default(),
            alerts: Arc::default(),
            learner: actor("an", Role::User),
        }
    }

    async fn enroll(&self, locale: Locale) -> Result<StartedEnrollment, AppError> {
        self.enroll_in(&self.course, locale).await
    }

    async fn enroll_in(
        &self,
        course: &CourseId,
        locale: Locale,
    ) -> Result<StartedEnrollment, AppError> {
        StartEnrollment::new(
            self.studio.store.clone(),
            self.enrollments.clone(),
            self.enrollments.clone(),
            Arc::new(FakeProfiles::with(&[("an", None)])),
            self.stripe.clone(),
        )
        .execute(&self.learner, course, locale)
        .await
    }

    /// The learner paid `amount` in the checkout `id`.
    fn pay(&self, id: &str, amount: i64) -> Checkout {
        let checkout = Checkout {
            id: id.to_owned(),
            is_paid: true,
            amount_minor: Some(amount),
            customer_id: Some("cus_1".to_owned()),
            user_id: Some(self.learner.user_id.clone()),
            course_id: Some(self.course.clone()),
            enrollment_id: Some(EnrollmentId::new(format!("e-{}", self.course))),
        };
        self.report(checkout.clone());
        checkout
    }

    fn report(&self, checkout: Checkout) {
        *self.stripe.checkout.lock().unwrap() = Some(checkout);
    }

    fn activator(&self) -> CheckoutActivator {
        let enrollments = self.enrollments.clone();
        CheckoutActivator::new(enrollments.clone(), enrollments, self.alerts.clone())
    }

    async fn confirm(&self) -> Result<(), AppError> {
        ConfirmCheckout::new(self.stripe.clone(), self.activator())
            .execute(&self.learner, "cs_1")
            .await
    }

    async fn event(&self, signature: &str) -> Result<(), AppError> {
        HandlePaymentEvent::new(self.stripe.clone(), self.activator())
            .execute(b"{}", signature)
            .await
    }

    fn status(&self) -> EnrollmentStatus {
        self.enrollments.only().status
    }

    fn alerts(&self) -> Vec<(String, UnusedReason)> {
        let alerts = self.alerts.0.lock().unwrap();
        alerts
            .iter()
            .map(|alert| (alert.checkout_id.clone(), alert.reason))
            .collect()
    }
}

#[tokio::test]
async fn a_paid_course_leads_to_a_checkout_in_the_buyers_language() {
    let shop = Shop::new().await;
    let started = shop.enroll(Locale::Vi).await.unwrap();
    assert!(matches!(started, StartedEnrollment::Pending(url) if url.path() == "/cs_1"));
    assert_eq!(
        (shop.status(), shop.enrollments.only().amount_minor),
        (EnrollmentStatus::Pending, 9900)
    );
    *shop.enrollments.price_id.lock().unwrap() = Some("price_1".to_owned());
    shop.enroll(Locale::En).await.unwrap();
    let requests = shop.stripe.requests.lock().unwrap();
    assert_eq!(
        (requests[0].title.as_str(), requests[0].amount_minor),
        ("Rust (vi)", 9900)
    );
    assert_eq!(
        (
            requests[0].price_id.as_deref(),
            requests[0].customer_id.as_str()
        ),
        (None, "cus_1")
    );
    assert_eq!(
        (requests[1].title.as_str(), requests[1].price_id.as_deref()),
        ("Rust", Some("price_1"))
    );
    // The second time the learner is known.
    let customers = shop.stripe.customers.lock().unwrap();
    assert_eq!(*customers, [("an@example.com".to_owned(), "an".to_owned())]);
}

#[tokio::test]
async fn only_published_courses_can_be_bought() {
    for status in [CourseStatus::Draft, CourseStatus::Archived] {
        let shop = Shop::with(draft("rust", status)).await;
        assert_eq!(
            shop.enroll(Locale::En).await.unwrap_err().code,
            "COURSE_NOT_FOUND"
        );
    }
    let shop = Shop::new().await;
    let error = shop
        .enroll_in(&CourseId::new("x"), Locale::En)
        .await
        .unwrap_err();
    assert_eq!(error.code, "COURSE_NOT_FOUND");
}

#[tokio::test]
async fn a_free_course_needs_no_payment() {
    let mut free = draft("rust", CourseStatus::Published);
    free.details.price = 0;
    let shop = Shop::with(free).await;
    for _ in 0..2 {
        assert_eq!(
            shop.enroll(Locale::En).await.unwrap(),
            StartedEnrollment::Active
        );
    }
    assert_eq!(shop.status(), EnrollmentStatus::Active);
    assert!(shop.stripe.customers.lock().unwrap().is_empty());
    assert!(shop.stripe.requests.lock().unwrap().is_empty());
}

#[tokio::test]
async fn nothing_is_stored_when_the_provider_is_down() {
    let mut shop = Shop::new().await;
    shop.stripe = Arc::new(FakeStripe {
        is_down: true,
        ..FakeStripe::default()
    });
    assert_eq!(
        shop.enroll(Locale::En).await.unwrap_err().code,
        "PAYMENT_UNAVAILABLE"
    );
    assert!(shop.enrollments.rows.lock().unwrap().is_empty());
}

#[tokio::test]
async fn the_learner_and_the_provider_may_both_report_a_payment() {
    let shop = Shop::new().await;
    shop.enroll(Locale::En).await.unwrap();
    shop.pay("cs_1", 9900);
    shop.confirm().await.unwrap();
    assert_eq!(shop.status(), EnrollmentStatus::Active);
    shop.confirm().await.unwrap();
    shop.event("valid").await.unwrap();
    assert_eq!(shop.alerts(), []);
    assert_eq!(
        shop.enroll(Locale::En).await.unwrap(),
        StartedEnrollment::Active
    );
    assert_eq!(shop.stripe.requests.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn the_price_at_the_checkout_is_honoured() {
    let shop = Shop::new().await;
    shop.enroll(Locale::En).await.unwrap();
    shop.pay("cs_1", 4900);
    shop.event("valid").await.unwrap();
    let enrollment = shop.enrollments.only();
    assert_eq!(
        (enrollment.status, enrollment.amount_minor),
        (EnrollmentStatus::Active, 4900)
    );
}

#[tokio::test]
async fn a_checkout_must_be_paid_and_belong_to_the_learner() {
    let shop = Shop::new().await;
    shop.enroll(Locale::En).await.unwrap();
    assert_eq!(shop.confirm().await.unwrap_err().code, "CHECKOUT_NOT_FOUND");
    let paid = shop.pay("cs_1", 9900);
    let stranger = Some(UserId::new("bo"));
    let customer = Some("cus_2".to_owned());
    for (checkout, code) in [
        (
            Checkout {
                is_paid: false,
                ..paid.clone()
            },
            "CHECKOUT_NOT_PAID",
        ),
        (
            Checkout {
                user_id: stranger,
                ..paid.clone()
            },
            "CHECKOUT_NOT_YOURS",
        ),
        (
            Checkout {
                customer_id: customer,
                ..paid.clone()
            },
            "CHECKOUT_NOT_YOURS",
        ),
        (
            Checkout {
                course_id: None,
                ..paid.clone()
            },
            "CHECKOUT_INVALID",
        ),
        (
            Checkout {
                course_id: Some(CourseId::new("x")),
                ..paid
            },
            "ENROLLMENT_NOT_FOUND",
        ),
    ] {
        shop.report(checkout);
        assert_eq!(shop.confirm().await.unwrap_err().code, code);
        assert_eq!(shop.status(), EnrollmentStatus::Pending);
    }
}

#[tokio::test]
async fn a_payment_that_buys_nothing_reaches_the_owner() {
    let shop = Shop::new().await;
    shop.enroll(Locale::En).await.unwrap();
    shop.pay("cs_1", 9900);
    shop.event("valid").await.unwrap();
    let second = shop.pay("cs_2", 9900);
    shop.event("valid").await.unwrap();
    shop.confirm().await.unwrap();
    let gone = Some(EnrollmentId::new("gone"));
    let other = Some("cus_2".to_owned());
    for checkout in [
        Checkout {
            id: "cs_3".to_owned(),
            enrollment_id: gone,
            ..second.clone()
        },
        Checkout {
            id: "cs_4".to_owned(),
            user_id: None,
            ..second.clone()
        },
        Checkout {
            id: "cs_5".to_owned(),
            customer_id: other,
            ..second
        },
    ] {
        shop.report(checkout);
        shop.event("valid").await.unwrap();
    }
    let expected = [
        ("cs_2", UnusedReason::PaidTwice),
        ("cs_2", UnusedReason::PaidTwice),
        ("cs_3", UnusedReason::EnrollmentMissing),
        ("cs_4", UnusedReason::NotOurs),
        ("cs_5", UnusedReason::NotOurs),
    ];
    let expected = expected.map(|(id, reason)| (id.to_owned(), reason));
    assert_eq!(shop.alerts(), expected);
}

#[tokio::test]
async fn other_messages_change_nothing() {
    let shop = Shop::new().await;
    shop.enroll(Locale::En).await.unwrap();
    shop.event("valid").await.unwrap();
    let paid = shop.pay("cs_1", 9900);
    assert_eq!(
        shop.event("forged").await.unwrap_err().code,
        "INVALID_SIGNATURE"
    );
    shop.report(Checkout {
        is_paid: false,
        ..paid
    });
    shop.event("valid").await.unwrap();
    assert_eq!(shop.status(), EnrollmentStatus::Pending);
    assert_eq!(shop.alerts(), []);
}

#[tokio::test]
async fn the_course_page_knows_who_has_the_course() {
    let shop = Shop::new().await;
    let check = CheckEnrollment::new(shop.studio.store.clone());
    assert!(!check.execute(&shop.learner, &shop.course).await.unwrap());
    let pair = (shop.learner.user_id.clone(), shop.course.clone());
    shop.studio.store.enrolled.lock().unwrap().insert(pair);
    assert!(check.execute(&shop.learner, &shop.course).await.unwrap());
}
