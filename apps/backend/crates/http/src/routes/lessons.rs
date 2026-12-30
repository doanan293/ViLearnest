//! `/api/v1/lessons`: lessons for learners.

use std::sync::Arc;

use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    routing::{get, put},
};
use backend_domain::ids::LessonId;
use serde::Serialize;

use crate::{
    container::Container, extract::locale::RequestLocale, problem::HttpResult,
    routes::courses::title, session::CurrentActor,
};

type App = State<Arc<Container>>;

/// The endpoints below `/api/v1/lessons`.
pub fn routes() -> Router<Arc<Container>> {
    Router::new()
        .route("/{lesson_id}", get(get_lesson))
        .route("/{lesson_id}/completion", put(complete_lesson))
}

#[derive(Serialize)]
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

#[derive(Serialize)]
struct ChapterLink {
    id: String,
    title: String,
}

#[derive(Serialize)]
struct CourseLink {
    id: String,
    title: String,
    slug: String,
}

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
