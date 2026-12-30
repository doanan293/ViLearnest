//! `/api/v1/enrollments`: getting courses.

use std::sync::Arc;

use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    routing::{get, post},
};
use backend_application::enrollments::start_enrollment::StartedEnrollment;
use backend_domain::{enrollments::enrollment::EnrolledCourse, ids::CourseId, locale::Locale};
use serde::{Deserialize, Serialize};
use url::Url;

use crate::{
    container::Container,
    extract::{json::ValidJson, locale::RequestLocale},
    problem::HttpResult,
    routes::courses::CourseCard,
    session::CurrentActor,
};

type App = State<Arc<Container>>;

/// The endpoints below `/api/v1/enrollments`.
pub fn routes() -> Router<Arc<Container>> {
    Router::new()
        .route("/", get(list_courses).post(start))
        .route("/confirm", post(confirm))
        .route("/courses/{course_id}", get(check))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct StartBody {
    course_id: String,
    locale: Option<String>,
}

#[derive(Serialize)]
#[serde(
    tag = "status",
    rename_all = "lowercase",
    rename_all_fields = "camelCase"
)]
enum StartedBody {
    Active,
    Pending { checkout_url: Url },
}

impl From<StartedEnrollment> for StartedBody {
    fn from(started: StartedEnrollment) -> Self {
        match started {
            StartedEnrollment::Active => Self::Active,
            StartedEnrollment::Pending(checkout_url) => Self::Pending { checkout_url },
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ConfirmBody {
    session_id: String,
}

#[derive(Serialize)]
struct EnrolledBody {
    enrolled: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct EnrolledCourseBody {
    #[serde(flatten)]
    card: CourseCard,
    total_lessons: i64,
    completed_lessons: i64,
}

impl EnrolledCourseBody {
    fn new(enrolled: EnrolledCourse, locale: Locale) -> Self {
        Self {
            card: CourseCard::new(enrolled.course, locale),
            total_lessons: enrolled.total_lessons,
            completed_lessons: enrolled.completed_lessons,
        }
    }
}

async fn list_courses(
    State(app): App,
    CurrentActor(actor): CurrentActor,
    RequestLocale(locale): RequestLocale,
) -> HttpResult<Json<Vec<EnrolledCourseBody>>> {
    let courses = app
        .enrollments
        .list_enrolled_courses
        .execute(&actor)
        .await?;
    let bodies = courses
        .into_iter()
        .map(|course| EnrolledCourseBody::new(course, locale));
    Ok(Json(bodies.collect()))
}

async fn start(
    State(app): App,
    CurrentActor(actor): CurrentActor,
    ValidJson(body): ValidJson<StartBody>,
) -> HttpResult<Json<StartedBody>> {
    let locale = Locale::parse(body.locale.as_deref());
    let course = CourseId::new(body.course_id);
    let start = &app.enrollments.start_enrollment;
    let started = start.execute(&actor, &course, locale).await?;
    Ok(Json(started.into()))
}

async fn confirm(
    State(app): App,
    CurrentActor(actor): CurrentActor,
    ValidJson(body): ValidJson<ConfirmBody>,
) -> HttpResult<StatusCode> {
    let confirm = &app.enrollments.confirm_checkout;
    confirm.execute(&actor, &body.session_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn check(
    State(app): App,
    CurrentActor(actor): CurrentActor,
    Path(course_id): Path<String>,
) -> HttpResult<Json<EnrolledBody>> {
    let check = &app.enrollments.check_enrollment;
    let enrolled = check.execute(&actor, &CourseId::new(course_id)).await?;
    Ok(Json(EnrolledBody { enrolled }))
}
