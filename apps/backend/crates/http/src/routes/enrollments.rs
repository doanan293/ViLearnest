//! `/api/v1/enrollments`: getting courses.

use std::sync::Arc;

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use backend_application::enrollments::start_enrollment::StartedEnrollment;
use backend_domain::{enrollments::enrollment::EnrolledCourse, ids::CourseId, locale::Locale};
use serde::{Deserialize, Serialize};
use url::Url;

use utoipa::ToSchema;
use utoipa_axum::{router::OpenApiRouter, routes};

use crate::{
    container::Container,
    extract::{json::ValidJson, locale::RequestLocale},
    problem::HttpResult,
    routes::courses::CourseCard,
    session::CurrentActor,
};

type App = State<Arc<Container>>;

/// The endpoints below `/api/v1/enrollments`.
#[must_use]
pub fn routes() -> OpenApiRouter<Arc<Container>> {
    OpenApiRouter::new()
        .routes(routes!(list_enrolled_courses, start_enrollment))
        .routes(routes!(confirm_checkout))
        .routes(routes!(check_enrollment))
}

#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[schema(as = EnrollmentBody)]
struct StartBody {
    course_id: String,
    locale: Option<String>,
}

#[derive(Serialize, ToSchema)]
#[serde(tag = "status", rename_all = "lowercase")]
#[schema(as = EnrollmentStarted)]
enum StartedBody {
    Active,
    #[serde(rename_all = "camelCase")]
    Pending {
        checkout_url: Url,
    },
}

impl From<StartedEnrollment> for StartedBody {
    fn from(started: StartedEnrollment) -> Self {
        match started {
            StartedEnrollment::Active => Self::Active,
            StartedEnrollment::Pending(checkout_url) => Self::Pending { checkout_url },
        }
    }
}

#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ConfirmBody {
    session_id: String,
}

#[derive(Serialize, ToSchema)]
#[schema(as = EnrollmentCheck)]
struct EnrolledBody {
    enrolled: bool,
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
#[schema(as = EnrolledCourse)]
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

#[utoipa::path(
    get,
    path = "/",
    params(RequestLocale),
    responses((status = OK, body = Vec<EnrolledCourseBody>))
)]
async fn list_enrolled_courses(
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

#[utoipa::path(
    post,
    path = "/",
    request_body = StartBody,
    responses((status = OK, body = StartedBody), (status = 404, description = "There is no such course or checkout"))
)]
async fn start_enrollment(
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

#[utoipa::path(
    post,
    path = "/confirm",
    request_body = ConfirmBody,
    responses((status = NO_CONTENT), (status = 404, description = "There is no such course or checkout"))
)]
async fn confirm_checkout(
    State(app): App,
    CurrentActor(actor): CurrentActor,
    ValidJson(body): ValidJson<ConfirmBody>,
) -> HttpResult<StatusCode> {
    let confirm = &app.enrollments.confirm_checkout;
    confirm.execute(&actor, &body.session_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    get,
    path = "/courses/{course_id}",
    responses((status = OK, body = EnrolledBody))
)]
async fn check_enrollment(
    State(app): App,
    CurrentActor(actor): CurrentActor,
    Path(course_id): Path<String>,
) -> HttpResult<Json<EnrolledBody>> {
    let check = &app.enrollments.check_enrollment;
    let enrolled = check.execute(&actor, &CourseId::new(course_id)).await?;
    Ok(Json(EnrolledBody { enrolled }))
}
