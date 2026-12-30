//! `/api/v1/admin/dashboard`: numbers for admins.

use std::sync::Arc;

use axum::{Json, Router, extract::State, routing::get};
use backend_domain::dashboard::stats::{DashboardStats, EnrollmentDay};
use serde::Serialize;

use crate::{container::Container, problem::HttpResult, session::CurrentActor};

type App = State<Arc<Container>>;

/// The endpoints below `/api/v1/admin/dashboard`.
pub fn routes() -> Router<Arc<Container>> {
    Router::new()
        .route("/stats", get(stats))
        .route("/enrollment-stats", get(enrollment_stats))
}

#[derive(Serialize)]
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

#[derive(Serialize)]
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

async fn stats(State(app): App, CurrentActor(actor): CurrentActor) -> HttpResult<Json<Totals>> {
    let stats = app.dashboard.get_dashboard_stats.execute(&actor).await?;
    Ok(Json(stats.into()))
}

async fn enrollment_stats(
    State(app): App,
    CurrentActor(actor): CurrentActor,
) -> HttpResult<Json<Vec<Day>>> {
    let days = app.dashboard.get_enrollment_stats.execute(&actor).await?;
    Ok(Json(days.into_iter().map(Day::from).collect()))
}
