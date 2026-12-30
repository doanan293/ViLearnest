//! `/api/v1/admin/users`: looking after users.

use std::sync::Arc;

use axum::{
    Json,
    extract::{Path, State},
};
use backend_domain::{ids::UserId, profiles::profile::UserProfile};
use serde::Serialize;
use time::OffsetDateTime;

use utoipa::ToSchema;
use utoipa_axum::{router::OpenApiRouter, routes};

use crate::{
    container::Container,
    extract::json::ValidJson,
    problem::HttpResult,
    routes::profile::{ProfileBody, RoleName, UserProfileBody},
    session::CurrentActor,
};

type App = State<Arc<Container>>;

/// The endpoints below `/api/v1/admin/users`.
#[must_use]
pub fn routes() -> OpenApiRouter<Arc<Container>> {
    OpenApiRouter::new()
        .routes(routes!(list_users))
        .routes(routes!(get_user_profile, update_user_profile))
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
struct UserSummary {
    id: String,
    name: String,
    email: String,
    image: Option<String>,
    role: RoleName,
    #[serde(with = "time::serde::rfc3339")]
    created_at: OffsetDateTime,
    phone_number: Option<String>,
    phone_verified: bool,
}

impl From<UserProfile> for UserSummary {
    fn from(user: UserProfile) -> Self {
        let profile = user.profile.unwrap_or_default();
        Self {
            id: user.id.to_string(),
            name: user.name,
            email: user.email,
            image: user.image,
            role: user.role.into(),
            created_at: user.created_at,
            phone_number: profile.texts.phone_number,
            phone_verified: profile.is_phone_verified,
        }
    }
}

#[utoipa::path(
    get,
    path = "/",
    responses((status = OK, body = Vec<UserSummary>))
)]
async fn list_users(
    State(app): App,
    CurrentActor(actor): CurrentActor,
) -> HttpResult<Json<Vec<UserSummary>>> {
    let users = app.profiles.list_users.execute(&actor).await?;
    Ok(Json(users.into_iter().map(UserSummary::from).collect()))
}

#[utoipa::path(
    get,
    path = "/{user_id}/profile",
    responses((status = OK, body = UserProfileBody))
)]
async fn get_user_profile(
    State(app): App,
    CurrentActor(actor): CurrentActor,
    Path(id): Path<String>,
) -> HttpResult<Json<UserProfileBody>> {
    let user = app
        .profiles
        .get_profile
        .execute(&actor, &UserId::new(id))
        .await?;
    Ok(Json(user.into()))
}

#[utoipa::path(
    put,
    path = "/{user_id}/profile",
    request_body = ProfileBody,
    responses((status = OK, body = UserProfileBody))
)]
async fn update_user_profile(
    State(app): App,
    CurrentActor(actor): CurrentActor,
    Path(id): Path<String>,
    ValidJson(body): ValidJson<ProfileBody>,
) -> HttpResult<Json<UserProfileBody>> {
    let id = UserId::new(id);
    let user = app
        .profiles
        .update_profile
        .execute(&actor, &id, body.into())
        .await?;
    Ok(Json(user.into()))
}
