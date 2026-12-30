//! `/api/v1/lessons`: lessons for learners.

use std::sync::Arc;

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use backend_domain::ids::LessonId;
use serde::Serialize;

use utoipa::ToSchema;
use utoipa_axum::{router::OpenApiRouter, routes};

use crate::{
    container::Container, extract::locale::RequestLocale, problem::HttpResult,
    routes::courses::title, session::CurrentActor,
};

type App = State<Arc<Container>>;

/// The endpoints below `/api/v1/lessons`.
#[must_use]
pub fn routes() -> OpenApiRouter<Arc<Container>> {
    OpenApiRouter::new()
        .routes(routes!(get_lesson))
        .routes(routes!(complete_lesson))
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
struct LessonPage {
    id: String,
    title: String,
    description: Option<String>,
    thumbnail_key: Option<String>,
    video_key: Option<String>,
    position: i32,
    completed: bool,
    chapter: ChapterLink,
    course: CourseLink,
}

#[derive(Serialize, ToSchema)]
struct ChapterLink {
    id: String,
    title: String,
}

#[derive(Serialize, ToSchema)]
struct CourseLink {
    id: String,
    title: String,
    slug: String,
}

#[utoipa::path(
    get,
    path = "/{lesson_id}",
    params(RequestLocale),
    responses((status = OK, body = LessonPage), (status = 403, description = "The learner does not have the course"))
)]
async fn get_lesson(
    State(app): App,
    CurrentActor(actor): CurrentActor,
    Path(id): Path<String>,
    RequestLocale(locale): RequestLocale,
) -> HttpResult<Json<LessonPage>> {
    let found = app
        .learning
        .get_lesson
        .execute(&actor, &LessonId::new(id))
        .await?;
    let lesson = found.lesson;
    Ok(Json(LessonPage {
        id: lesson.id.to_string(),
        title: title(&lesson.title, locale),
        description: lesson.description.pick(locale).map(str::to_owned),
        thumbnail_key: lesson.thumbnail_key,
        video_key: lesson.video_key,
        position: lesson.position,
        completed: found.is_completed,
        chapter: ChapterLink {
            id: lesson.chapter_id.to_string(),
            title: title(&lesson.chapter_title, locale),
        },
        course: CourseLink {
            id: lesson.course.id.to_string(),
            title: title(&lesson.course.details.title, locale),
            slug: lesson.course.details.slug,
        },
    }))
}

#[utoipa::path(
    put,
    path = "/{lesson_id}/completion",
    responses((status = NO_CONTENT))
)]
async fn complete_lesson(
    State(app): App,
    CurrentActor(actor): CurrentActor,
    Path(id): Path<String>,
) -> HttpResult<StatusCode> {
    app.learning
        .complete_lesson
        .execute(&actor, &LessonId::new(id))
        .await?;
    Ok(StatusCode::NO_CONTENT)
}
