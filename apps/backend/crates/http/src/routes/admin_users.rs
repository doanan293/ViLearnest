//! `/api/v1/admin/users`: looking after users.

use std::sync::Arc;

use axum::{
    Json, Router,
    extract::{Path, State},
    routing::get,
};
use backend_domain::{ids::UserId, profiles::profile::UserProfile};
use serde::Serialize;
use time::OffsetDateTime;

use crate::{
    container::Container,
    extract::json::ValidJson,
    problem::HttpResult,
    routes::profile::{ProfileBody, UserProfileBody, role_name},
    session::CurrentActor,
};

type App = State<Arc<Container>>;

/// The endpoints below `/api/v1/admin/users`.
pub fn routes() -> Router<Arc<Container>> {
    Router::new()
        .route("/", get(list_users))
        .route("/{user_id}/profile", get(get_profile).put(update_profile))
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct UserSummary {
    id: String,
    name: String,
    email: String,
    image: Option<String>,
    role: &'static str,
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
            role: role_name(user.role),
            created_at: user.created_at,
            phone_number: profile.texts.phone_number,
            phone_verified: profile.is_phone_verified,
        }
    }
}

async fn list_users(
    State(app): App,
    CurrentActor(actor): CurrentActor,
) -> HttpResult<Json<Vec<UserSummary>>> {
    let users = app.profiles.list_users.execute(&actor).await?;
    Ok(Json(users.into_iter().map(UserSummary::from).collect()))
}

async fn get_profile(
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

async fn update_profile(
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
