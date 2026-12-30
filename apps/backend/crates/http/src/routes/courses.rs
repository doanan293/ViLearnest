//! `/api/v1/courses`: the catalogue, and the table of contents for learners.

use std::sync::Arc;

use axum::{
    Json,
    extract::{Path, State},
};
use backend_application::learning::get_learner_course::LearnerCourse;
use backend_domain::{
    courses::course::{Course, CourseLevel, CourseOutline},
    ids::LessonId,
    locale::{Locale, LocalizedText},
};
use serde::{Deserialize, Serialize};

use utoipa::ToSchema;
use utoipa_axum::{router::OpenApiRouter, routes};

use crate::{
    container::Container, extract::locale::RequestLocale, problem::HttpResult,
    session::CurrentActor,
};

type App = State<Arc<Container>>;

/// The endpoints below `/api/v1/courses`.
#[must_use]
pub fn routes() -> OpenApiRouter<Arc<Container>> {
    OpenApiRouter::new()
        .routes(routes!(list_courses))
        .routes(routes!(get_course))
        .routes(routes!(get_learner_course))
}

/// How much a learner should already know.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, ToSchema)]
#[schema(as = CourseLevel)]
pub enum Level {
    /// Nothing.
    Beginner,
    /// The basics.
    Intermediate,
    /// A lot.
    Advanced,
}

impl From<CourseLevel> for Level {
    fn from(level: CourseLevel) -> Self {
        match level {
            CourseLevel::Beginner => Self::Beginner,
            CourseLevel::Intermediate => Self::Intermediate,
            CourseLevel::Advanced => Self::Advanced,
        }
    }
}

impl From<Level> for CourseLevel {
    fn from(level: Level) -> Self {
        match level {
            Level::Beginner => Self::Beginner,
            Level::Intermediate => Self::Intermediate,
            Level::Advanced => Self::Advanced,
        }
    }
}

/// A course in lists, in one language.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
#[schema(as = CourseSummary)]
pub struct CourseCard {
    id: String,
    title: String,
    small_description: Option<String>,
    file_key: String,
    price: i32,
    duration: i32,
    level: Level,
    category: String,
    slug: String,
}

impl CourseCard {
    /// Picks the language.
    #[must_use]
    pub fn new(course: Course, locale: Locale) -> Self {
        let details = course.details;
        Self {
            id: course.id.to_string(),
            title: title(&details.title, locale),
            small_description: details.small_description.pick(locale).map(str::to_owned),
            file_key: details.file_key,
            price: details.price,
            duration: details.duration,
            level: details.level.into(),
            category: details.category,
            slug: details.slug,
        }
    }
}

/// Every course, chapter and lesson has a title, so the empty one never shows.
#[must_use]
pub fn title(title: &LocalizedText, locale: Locale) -> String {
    title.pick(locale).unwrap_or_default().to_owned()
}

#[derive(Serialize, ToSchema)]
#[schema(as = CourseDetail)]
struct CoursePage {
    #[serde(flatten)]
    card: CourseCard,
    description: Option<String>,
    chapters: Vec<ChapterItem<LessonItem>>,
}

#[derive(Serialize, ToSchema)]
#[schema(as = LearnerCourse)]
struct LearnerCourseBody {
    #[serde(flatten)]
    card: CourseCard,
    chapters: Vec<ChapterItem<LearnerLessonItem>>,
}

#[derive(Serialize, ToSchema)]
struct ChapterItem<L> {
    id: String,
    title: String,
    position: i32,
    lessons: Vec<L>,
}

#[derive(Serialize, ToSchema)]
struct LessonItem {
    id: String,
    title: String,
    position: i32,
}

#[derive(Serialize, ToSchema)]
struct LearnerLessonItem {
    #[serde(flatten)]
    lesson: LessonItem,
    completed: bool,
}

fn chapters<L>(
    outline: &CourseOutline,
    locale: Locale,
    item: impl Fn(LessonItem) -> L,
) -> Vec<ChapterItem<L>> {
    let chapters = outline.chapters.iter().map(|chapter| ChapterItem {
        id: chapter.id.to_string(),
        title: title(&chapter.title, locale),
        position: chapter.position,
        lessons: chapter
            .lessons
            .iter()
            .map(|lesson| {
                item(LessonItem {
                    id: lesson.id.to_string(),
                    title: title(&lesson.title, locale),
                    position: lesson.position,
                })
            })
            .collect(),
    });
    chapters.collect()
}

#[utoipa::path(
    get,
    path = "/",
    params(RequestLocale),
    responses((status = OK, body = Vec<CourseCard>)),
    security(())
)]
async fn list_courses(
    State(app): App,
    RequestLocale(locale): RequestLocale,
) -> HttpResult<Json<Vec<CourseCard>>> {
    let courses = app.courses.list_courses.execute().await?;
    let cards = courses
        .into_iter()
        .map(|course| CourseCard::new(course, locale));
    Ok(Json(cards.collect()))
}

#[utoipa::path(
    get,
    path = "/by-slug/{slug}",
    params(RequestLocale),
    responses((status = OK, body = CoursePage)),
    security(())
)]
async fn get_course(
    State(app): App,
    Path(slug): Path<String>,
    RequestLocale(locale): RequestLocale,
) -> HttpResult<Json<CoursePage>> {
    let outline = app.courses.get_course.execute(&slug).await?;
    Ok(Json(CoursePage {
        chapters: chapters(&outline, locale, |lesson| lesson),
        description: outline.description.pick(locale).map(str::to_owned),
        card: CourseCard::new(outline.course, locale),
    }))
}

#[utoipa::path(
    get,
    path = "/by-slug/{slug}/sidebar",
    params(RequestLocale),
    responses((status = OK, body = LearnerCourseBody), (status = 403, description = "The learner does not have the course"))
)]
async fn get_learner_course(
    State(app): App,
    CurrentActor(actor): CurrentActor,
    Path(slug): Path<String>,
    RequestLocale(locale): RequestLocale,
) -> HttpResult<Json<LearnerCourseBody>> {
    let LearnerCourse { outline, completed } = app
        .learning
        .get_learner_course
        .execute(&actor, &slug)
        .await?;
    let done: Vec<&str> = completed.iter().map(LessonId::as_str).collect();
    Ok(Json(LearnerCourseBody {
        chapters: chapters(&outline, locale, |lesson| LearnerLessonItem {
            completed: done.contains(&lesson.id.as_str()),
            lesson,
        }),
        card: CourseCard::new(outline.course, locale),
    }))
}
