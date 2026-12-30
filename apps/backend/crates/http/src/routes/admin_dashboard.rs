//! `/api/v1/admin/dashboard`: numbers for admins.

use std::sync::Arc;

use axum::{Json, extract::State};
use backend_domain::dashboard::stats::{DashboardStats, EnrollmentDay};
use serde::Serialize;

use utoipa::ToSchema;
use utoipa_axum::{router::OpenApiRouter, routes};

use crate::{container::Container, problem::HttpResult, session::CurrentActor};

type App = State<Arc<Container>>;

/// The endpoints below `/api/v1/admin/dashboard`.
#[must_use]
pub fn routes() -> OpenApiRouter<Arc<Container>> {
    OpenApiRouter::new()
        .routes(routes!(get_dashboard_stats))
        .routes(routes!(get_enrollment_stats))
}

#[derive(Serialize, ToSchema)]
#[schema(as = DashboardStats)]
struct Totals {
    signups: i64,
    customers: i64,
    courses: i64,
    lessons: i64,
}

impl From<DashboardStats> for Totals {
    fn from(stats: DashboardStats) -> Self {
        Self {
            signups: stats.signups,
            customers: stats.customers,
            courses: stats.courses,
            lessons: stats.lessons,
        }
    }
}

#[derive(Serialize, ToSchema)]
#[schema(as = EnrollmentDay)]
struct Day {
    date: String,
    enrollments: i64,
}

impl From<EnrollmentDay> for Day {
    fn from(day: EnrollmentDay) -> Self {
        Self {
            date: day.date.to_string(),
            enrollments: day.enrollments,
        }
    }
}

#[utoipa::path(
    get,
    path = "/stats",
    responses((status = OK, body = Totals))
)]
async fn get_dashboard_stats(
    State(app): App,
    CurrentActor(actor): CurrentActor,
) -> HttpResult<Json<Totals>> {
    let stats = app.dashboard.get_dashboard_stats.execute(&actor).await?;
    Ok(Json(stats.into()))
}

#[utoipa::path(
    get,
    path = "/enrollment-stats",
    responses((status = OK, body = Vec<Day>))
)]
async fn get_enrollment_stats(
    State(app): App,
    CurrentActor(actor): CurrentActor,
) -> HttpResult<Json<Vec<Day>>> {
    let days = app.dashboard.get_enrollment_stats.execute(&actor).await?;
    Ok(Json(days.into_iter().map(Day::from).collect()))
}
