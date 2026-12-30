//! A checkout session, in the words of Stripe.

use std::collections::BTreeMap;

use backend_domain::{
    enrollments::checkout::Checkout,
    ids::{CourseId, EnrollmentId, UserId},
};
use serde::Deserialize;
use url::Url;

pub(crate) const USER_ID: &str = "userId";
pub(crate) const COURSE_ID: &str = "courseId";
pub(crate) const ENROLLMENT_ID: &str = "enrollmentId";

#[derive(Deserialize)]
pub(crate) struct Session {
    id: String,
    pub(crate) url: Option<Url>,
    payment_status: String,
    amount_total: Option<i64>,
    customer: Option<String>,
    metadata: Option<BTreeMap<String, String>>,
}

impl From<Session> for Checkout {
    fn from(session: Session) -> Self {
        let mut metadata = session.metadata.unwrap_or_default();
        Self {
            id: session.id,
            is_paid: session.payment_status == "paid",
            amount_minor: session.amount_total,
            customer_id: session.customer,
            user_id: metadata.remove(USER_ID).map(UserId::new),
            course_id: metadata.remove(COURSE_ID).map(CourseId::new),
            enrollment_id: metadata.remove(ENROLLMENT_ID).map(EnrollmentId::new),
        }
    }
}
