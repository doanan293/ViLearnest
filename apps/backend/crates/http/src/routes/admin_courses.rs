//! `/api/v1/admin`: managing courses, chapters and lessons. Answers hold both languages, and a
//! `title` in the language of the admin.

use std::sync::Arc;

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use backend_domain::{
    courses::{
        course::{
            Chapter, Course, CourseDetails, CourseDraft, CourseOutline, CourseStatus, Lesson,
            LessonChanges, LessonTitle,
        },
        ordering::OrderItem,
    },
    ids::{ChapterId, CourseId, LessonId},
    locale::{Locale, LocalizedText},
};
use serde::{Deserialize, Serialize};

use utoipa::ToSchema;
use utoipa_axum::{router::OpenApiRouter, routes};

use crate::{
    container::Container,
    extract::{json::ValidJson, locale::RequestLocale},
    problem::HttpResult,
    routes::courses::{CourseCard, Level, title},
    session::CurrentActor,
};

type App = State<Arc<Container>>;
type Created<T> = (StatusCode, Json<T>);

/// The endpoints below `/api/v1/admin` that change courses.
#[must_use]
pub fn routes() -> OpenApiRouter<Arc<Container>> {
    course_routes()
        .merge(chapter_routes())
        .merge(lesson_routes())
}

fn course_routes() -> OpenApiRouter<Arc<Container>> {
    OpenApiRouter::new()
        .routes(routes!(list_admin_courses, create_course))
        .routes(routes!(list_recent_courses))
        .routes(routes!(get_admin_course, update_course, delete_course))
}

fn chapter_routes() -> OpenApiRouter<Arc<Container>> {
    OpenApiRouter::new()
        .routes(routes!(create_chapter))
        .routes(routes!(reorder_chapters))
        .routes(routes!(delete_chapter))
}

fn lesson_routes() -> OpenApiRouter<Arc<Container>> {
    OpenApiRouter::new()
        .routes(routes!(create_lesson))
        .routes(routes!(reorder_lessons))
        .routes(routes!(get_admin_lesson, update_lesson, delete_lesson))
}

#[derive(Clone, Copy, Deserialize, Serialize, ToSchema)]
#[schema(as = CourseStatus)]
enum Status {
    Draft,
    Published,
    Archived,
}

impl From<CourseStatus> for Status {
    fn from(status: CourseStatus) -> Self {
        match status {
            CourseStatus::Draft => Self::Draft,
            CourseStatus::Published => Self::Published,
            CourseStatus::Archived => Self::Archived,
        }
    }
}

impl From<Status> for CourseStatus {
    fn from(status: Status) -> Self {
        match status {
            Status::Draft => Self::Draft,
            Status::Published => Self::Published,
            Status::Archived => Self::Archived,
        }
    }
}

#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct CourseBody {
    title_en: Option<String>,
    title_vi: Option<String>,
    small_description_en: Option<String>,
    small_description_vi: Option<String>,
    description_en: Option<String>,
    description_vi: Option<String>,
    file_key: String,
    price: i32,
    duration: i32,
    level: Level,
    category: String,
    slug: String,
    status: Status,
}

impl From<CourseBody> for CourseDraft {
    fn from(body: CourseBody) -> Self {
        Self {
            details: CourseDetails {
                title: LocalizedText {
                    en: body.title_en,
                    vi: body.title_vi,
                },
                small_description: LocalizedText {
                    en: body.small_description_en,
                    vi: body.small_description_vi,
                },
                file_key: body.file_key,
                price: body.price,
                duration: body.duration,
                level: body.level.into(),
                category: body.category,
                slug: body.slug,
                status: body.status.into(),
            },
            description: LocalizedText {
                en: body.description_en,
                vi: body.description_vi,
            },
        }
    }
}

#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct NameBody {
    name_en: Option<String>,
    name_vi: Option<String>,
}

impl From<NameBody> for LocalizedText {
    fn from(body: NameBody) -> Self {
        Self {
            en: body.name_en,
            vi: body.name_vi,
        }
    }
}

/// A missing field keeps its value, an empty one is removed.
#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct LessonBody {
    name_en: Option<String>,
    name_vi: Option<String>,
    description_en: Option<String>,
    description_vi: Option<String>,
    thumbnail_key: Option<String>,
    video_key: Option<String>,
}

impl From<LessonBody> for LessonChanges {
    fn from(body: LessonBody) -> Self {
        Self {
            title: LocalizedText {
                en: body.name_en,
                vi: body.name_vi,
            },
            description: LocalizedText {
                en: body.description_en,
                vi: body.description_vi,
            },
            thumbnail_key: body.thumbnail_key,
            video_key: body.video_key,
        }
    }
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
struct OrderBody {
    items: Vec<PlaceBody>,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
struct PlaceBody {
    id: String,
    position: i32,
}

impl From<OrderBody> for Vec<OrderItem> {
    fn from(body: OrderBody) -> Self {
        let items = body.items.into_iter();
        items
            .map(|PlaceBody { id, position }| OrderItem { id, position })
            .collect()
    }
}

#[derive(Serialize, ToSchema)]
#[schema(as = AdminCourseSummary)]
struct AdminCourseCard {
    #[serde(flatten)]
    card: CourseCard,
    status: Status,
}

impl AdminCourseCard {
    fn new(course: Course, locale: Locale) -> Self {
        let status = course.details.status.into();
        Self {
            card: CourseCard::new(course, locale),
            status,
        }
    }

    fn list(courses: Vec<Course>, locale: Locale) -> Json<Vec<Self>> {
        let cards = courses.into_iter().map(|course| Self::new(course, locale));
        Json(cards.collect())
    }
}

/// A title for display, and both languages for editing.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
struct Titles {
    title: String,
    title_en: Option<String>,
    title_vi: Option<String>,
}

impl Titles {
    fn new(text: LocalizedText, locale: Locale) -> Self {
        Self {
            title: title(&text, locale),
            title_en: text.en,
            title_vi: text.vi,
        }
    }
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
struct AdminCourse {
    id: String,
    #[serde(flatten)]
    titles: Titles,
    small_description_en: Option<String>,
    small_description_vi: Option<String>,
    description_en: Option<String>,
    description_vi: Option<String>,
    file_key: String,
    price: i32,
    duration: i32,
    level: Level,
    category: String,
    slug: String,
    status: Status,
    chapters: Vec<AdminChapter>,
}

impl AdminCourse {
    fn new(outline: CourseOutline, locale: Locale) -> Self {
        let details = outline.course.details;
        let chapters = outline.chapters.into_iter();
        Self {
            id: outline.course.id.to_string(),
            titles: Titles::new(details.title, locale),
            small_description_en: details.small_description.en,
            small_description_vi: details.small_description.vi,
            description_en: outline.description.en,
            description_vi: outline.description.vi,
            file_key: details.file_key,
            price: details.price,
            duration: details.duration,
            level: details.level.into(),
            category: details.category,
            slug: details.slug,
            status: details.status.into(),
            chapters: chapters
                .map(|chapter| AdminChapter::new(chapter, locale))
                .collect(),
        }
    }
}

#[derive(Serialize, ToSchema)]
struct AdminChapter {
    id: String,
    #[serde(flatten)]
    titles: Titles,
    position: i32,
    lessons: Vec<AdminLessonItem>,
}

impl AdminChapter {
    fn new(chapter: Chapter, locale: Locale) -> Self {
        let lessons = chapter.lessons.into_iter();
        Self {
            id: chapter.id.to_string(),
            titles: Titles::new(chapter.title, locale),
            position: chapter.position,
            lessons: lessons
                .map(|lesson| AdminLessonItem::new(lesson, locale))
                .collect(),
        }
    }
}

#[derive(Serialize, ToSchema)]
struct AdminLessonItem {
    id: String,
    #[serde(flatten)]
    titles: Titles,
    position: i32,
}

impl AdminLessonItem {
    fn new(lesson: LessonTitle, locale: Locale) -> Self {
        Self {
            id: lesson.id.to_string(),
            titles: Titles::new(lesson.title, locale),
            position: lesson.position,
        }
    }
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
struct AdminLesson {
    id: String,
    chapter_id: String,
    #[serde(flatten)]
    titles: Titles,
    description_en: Option<String>,
    description_vi: Option<String>,
    thumbnail_key: Option<String>,
    video_key: Option<String>,
    position: i32,
}

impl AdminLesson {
    fn new(lesson: Lesson, locale: Locale) -> Self {
        Self {
            id: lesson.id.to_string(),
            chapter_id: lesson.chapter_id.to_string(),
            titles: Titles::new(lesson.title, locale),
            description_en: lesson.description.en,
            description_vi: lesson.description.vi,
            thumbnail_key: lesson.thumbnail_key,
            video_key: lesson.video_key,
            position: lesson.position,
        }
    }
}

#[utoipa::path(
    get,
    path = "/courses",
    params(RequestLocale),
    responses((status = OK, body = Vec<AdminCourseCard>))
)]
async fn list_admin_courses(
    State(app): App,
    CurrentActor(actor): CurrentActor,
    RequestLocale(locale): RequestLocale,
) -> HttpResult<Json<Vec<AdminCourseCard>>> {
    let courses = app.courses.list_admin_courses.execute(&actor).await?;
    Ok(AdminCourseCard::list(courses, locale))
}

#[utoipa::path(
    get,
    path = "/courses/recent",
    params(RequestLocale),
    responses((status = OK, body = Vec<AdminCourseCard>))
)]
async fn list_recent_courses(
    State(app): App,
    CurrentActor(actor): CurrentActor,
    RequestLocale(locale): RequestLocale,
) -> HttpResult<Json<Vec<AdminCourseCard>>> {
    let courses = app.courses.list_recent_courses.execute(&actor).await?;
    Ok(AdminCourseCard::list(courses, locale))
}

#[utoipa::path(
    get,
    path = "/courses/{course_id}",
    params(RequestLocale),
    responses((status = OK, body = AdminCourse))
)]
async fn get_admin_course(
    State(app): App,
    CurrentActor(actor): CurrentActor,
    Path(id): Path<String>,
    RequestLocale(locale): RequestLocale,
) -> HttpResult<Json<AdminCourse>> {
    let id = CourseId::new(id);
    let outline = app.courses.get_admin_course.execute(&actor, &id).await?;
    Ok(Json(AdminCourse::new(outline, locale)))
}

#[utoipa::path(
    post,
    path = "/courses",
    request_body = CourseBody,
    params(RequestLocale),
    responses((status = CREATED, body = AdminCourse), (status = 409, description = "The name in the address is taken"))
)]
async fn create_course(
    State(app): App,
    CurrentActor(actor): CurrentActor,
    RequestLocale(locale): RequestLocale,
    ValidJson(body): ValidJson<CourseBody>,
) -> HttpResult<Created<AdminCourse>> {
    let outline = app
        .courses
        .create_course
        .execute(&actor, body.into())
        .await?;
    Ok((StatusCode::CREATED, Json(AdminCourse::new(outline, locale))))
}

#[utoipa::path(
    put,
    path = "/courses/{course_id}",
    request_body = CourseBody,
    params(RequestLocale),
    responses((status = OK, body = AdminCourse), (status = 409, description = "The name in the address is taken"))
)]
async fn update_course(
    State(app): App,
    CurrentActor(actor): CurrentActor,
    Path(id): Path<String>,
    RequestLocale(locale): RequestLocale,
    ValidJson(body): ValidJson<CourseBody>,
) -> HttpResult<Json<AdminCourse>> {
    let (id, draft) = (CourseId::new(id), body.into());
    let outline = app
        .courses
        .update_course
        .execute(&actor, &id, &draft)
        .await?;
    Ok(Json(AdminCourse::new(outline, locale)))
}

#[utoipa::path(
    delete,
    path = "/courses/{course_id}",
    responses((status = NO_CONTENT))
)]
async fn delete_course(
    State(app): App,
    CurrentActor(actor): CurrentActor,
    Path(id): Path<String>,
) -> HttpResult<StatusCode> {
    let id = CourseId::new(id);
    app.courses.delete_course.execute(&actor, &id).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    post,
    path = "/courses/{course_id}/chapters",
    request_body = NameBody,
    params(RequestLocale),
    responses((status = CREATED, body = AdminChapter))
)]
async fn create_chapter(
    State(app): App,
    CurrentActor(actor): CurrentActor,
    Path(id): Path<String>,
    RequestLocale(locale): RequestLocale,
    ValidJson(body): ValidJson<NameBody>,
) -> HttpResult<Created<AdminChapter>> {
    let id = CourseId::new(id);
    let chapter = app
        .courses
        .create_chapter
        .execute(&actor, &id, body.into())
        .await?;
    Ok((
        StatusCode::CREATED,
        Json(AdminChapter::new(chapter, locale)),
    ))
}

#[utoipa::path(
    put,
    path = "/courses/{course_id}/chapters/order",
    request_body = OrderBody,
    responses((status = NO_CONTENT))
)]
async fn reorder_chapters(
    State(app): App,
    CurrentActor(actor): CurrentActor,
    Path(id): Path<String>,
    ValidJson(body): ValidJson<OrderBody>,
) -> HttpResult<StatusCode> {
    let (id, items) = (CourseId::new(id), Vec::from(body));
    app.courses
        .reorder_chapters
        .execute(&actor, &id, &items)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    delete,
    path = "/chapters/{chapter_id}",
    responses((status = NO_CONTENT))
)]
async fn delete_chapter(
    State(app): App,
    CurrentActor(actor): CurrentActor,
    Path(id): Path<String>,
) -> HttpResult<StatusCode> {
    let id = ChapterId::new(id);
    app.courses.delete_chapter.execute(&actor, &id).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    post,
    path = "/chapters/{chapter_id}/lessons",
    request_body = NameBody,
    params(RequestLocale),
    responses((status = CREATED, body = AdminLessonItem))
)]
async fn create_lesson(
    State(app): App,
    CurrentActor(actor): CurrentActor,
    Path(id): Path<String>,
    RequestLocale(locale): RequestLocale,
    ValidJson(body): ValidJson<NameBody>,
) -> HttpResult<Created<AdminLessonItem>> {
    let id = ChapterId::new(id);
    let lesson = app
        .courses
        .create_lesson
        .execute(&actor, &id, body.into())
        .await?;
    Ok((
        StatusCode::CREATED,
        Json(AdminLessonItem::new(lesson, locale)),
    ))
}

#[utoipa::path(
    put,
    path = "/chapters/{chapter_id}/lessons/order",
    request_body = OrderBody,
    responses((status = NO_CONTENT))
)]
async fn reorder_lessons(
    State(app): App,
    CurrentActor(actor): CurrentActor,
    Path(id): Path<String>,
    ValidJson(body): ValidJson<OrderBody>,
) -> HttpResult<StatusCode> {
    let (id, items) = (ChapterId::new(id), Vec::from(body));
    app.courses
        .reorder_lessons
        .execute(&actor, &id, &items)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    get,
    path = "/lessons/{lesson_id}",
    params(RequestLocale),
    responses((status = OK, body = AdminLesson))
)]
async fn get_admin_lesson(
    State(app): App,
    CurrentActor(actor): CurrentActor,
    Path(id): Path<String>,
    RequestLocale(locale): RequestLocale,
) -> HttpResult<Json<AdminLesson>> {
    let id = LessonId::new(id);
    let lesson = app.courses.get_admin_lesson.execute(&actor, &id).await?;
    Ok(Json(AdminLesson::new(lesson, locale)))
}

#[utoipa::path(
    put,
    path = "/lessons/{lesson_id}",
    request_body = LessonBody,
    params(RequestLocale),
    responses((status = OK, body = AdminLesson))
)]
async fn update_lesson(
    State(app): App,
    CurrentActor(actor): CurrentActor,
    Path(id): Path<String>,
    RequestLocale(locale): RequestLocale,
    ValidJson(body): ValidJson<LessonBody>,
) -> HttpResult<Json<AdminLesson>> {
    let (id, changes) = (LessonId::new(id), body.into());
    let lesson = app
        .courses
        .update_lesson
        .execute(&actor, &id, &changes)
        .await?;
    Ok(Json(AdminLesson::new(lesson, locale)))
}

#[utoipa::path(
    delete,
    path = "/lessons/{lesson_id}",
    responses((status = NO_CONTENT))
)]
async fn delete_lesson(
    State(app): App,
    CurrentActor(actor): CurrentActor,
    Path(id): Path<String>,
) -> HttpResult<StatusCode> {
    let id = LessonId::new(id);
    app.courses.delete_lesson.execute(&actor, &id).await?;
    Ok(StatusCode::NO_CONTENT)
}
