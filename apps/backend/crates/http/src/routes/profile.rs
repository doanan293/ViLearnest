//! `/api/v1/profile`: the profile of the signed-in user.

use std::sync::Arc;

use axum::{Json, extract::State};
use backend_domain::{
    actor::Role,
    profiles::profile::{Profile, ProfileInput, ProfileTexts, UserProfile},
};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

use utoipa::ToSchema;
use utoipa_axum::{router::OpenApiRouter, routes};

use crate::{
    container::Container, extract::json::ValidJson, problem::HttpResult, session::CurrentActor,
};

type App = State<Arc<Container>>;

/// The endpoints below `/api/v1/profile`.
#[must_use]
pub fn routes() -> OpenApiRouter<Arc<Container>> {
    OpenApiRouter::new().routes(routes!(get_my_profile, update_my_profile))
}

/// What somebody may do.
#[derive(Clone, Copy, Debug, Serialize, ToSchema)]
#[serde(rename_all = "lowercase")]
#[schema(as = Role)]
pub enum RoleName {
    /// Manages courses and users.
    Admin,
    /// Learns.
    User,
}

impl From<Role> for RoleName {
    fn from(role: Role) -> Self {
        match role {
            Role::Admin => Self::Admin,
            Role::User => Self::User,
        }
    }
}

/// What somebody typed. It replaces the whole profile, so a missing field becomes empty.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ProfileBody {
    name: String,
    image: Option<String>,
    date_of_birth: Option<String>,
    gender: Option<String>,
    phone_number: Option<String>,
    country: Option<String>,
    province: Option<String>,
    district: Option<String>,
    ward: Option<String>,
    address_line: Option<String>,
    bio: Option<String>,
    facebook_url: Option<String>,
    linkedin_url: Option<String>,
    github_url: Option<String>,
    website_url: Option<String>,
    occupation: Option<String>,
    organization: Option<String>,
    education: Option<String>,
}

impl From<ProfileBody> for ProfileInput {
    fn from(body: ProfileBody) -> Self {
        Self {
            name: body.name,
            image: body.image,
            date_of_birth: body.date_of_birth,
            texts: ProfileTexts {
                gender: body.gender,
                phone_number: body.phone_number,
                country: body.country,
                province: body.province,
                district: body.district,
                ward: body.ward,
                address_line: body.address_line,
                bio: body.bio,
                facebook_url: body.facebook_url,
                linkedin_url: body.linkedin_url,
                github_url: body.github_url,
                website_url: body.website_url,
                occupation: body.occupation,
                organization: body.organization,
                education: body.education,
            },
        }
    }
}

/// A user with their profile.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
#[schema(as = UserProfile)]
pub struct UserProfileBody {
    id: String,
    name: String,
    email: String,
    image: Option<String>,
    role: RoleName,
    #[serde(with = "time::serde::rfc3339")]
    created_at: OffsetDateTime,
    profile: Option<ProfileDetails>,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
struct ProfileDetails {
    date_of_birth: Option<String>,
    gender: Option<String>,
    phone_number: Option<String>,
    phone_verified: bool,
    country: Option<String>,
    province: Option<String>,
    district: Option<String>,
    ward: Option<String>,
    address_line: Option<String>,
    bio: Option<String>,
    facebook_url: Option<String>,
    linkedin_url: Option<String>,
    github_url: Option<String>,
    website_url: Option<String>,
    occupation: Option<String>,
    organization: Option<String>,
    education: Option<String>,
}

impl From<UserProfile> for UserProfileBody {
    fn from(user: UserProfile) -> Self {
        Self {
            id: user.id.to_string(),
            name: user.name,
            email: user.email,
            image: user.image,
            role: user.role.into(),
            created_at: user.created_at,
            profile: user.profile.map(ProfileDetails::from),
        }
    }
}

impl From<Profile> for ProfileDetails {
    fn from(profile: Profile) -> Self {
        let texts = profile.texts;
        Self {
            date_of_birth: profile.date_of_birth.map(|date| date.to_string()),
            gender: texts.gender,
            phone_number: texts.phone_number,
            phone_verified: profile.is_phone_verified,
            country: texts.country,
            province: texts.province,
            district: texts.district,
            ward: texts.ward,
            address_line: texts.address_line,
            bio: texts.bio,
            facebook_url: texts.facebook_url,
            linkedin_url: texts.linkedin_url,
            github_url: texts.github_url,
            website_url: texts.website_url,
            occupation: texts.occupation,
            organization: texts.organization,
            education: texts.education,
        }
    }
}

#[utoipa::path(
    get,
    path = "/me",
    responses((status = OK, body = UserProfileBody))
)]
async fn get_my_profile(
    State(app): App,
    CurrentActor(actor): CurrentActor,
) -> HttpResult<Json<UserProfileBody>> {
    let user = app
        .profiles
        .get_profile
        .execute(&actor, &actor.user_id)
        .await?;
    Ok(Json(user.into()))
}

#[utoipa::path(
    put,
    path = "/me",
    request_body = ProfileBody,
    responses((status = OK, body = UserProfileBody))
)]
async fn update_my_profile(
    State(app): App,
    CurrentActor(actor): CurrentActor,
    ValidJson(body): ValidJson<ProfileBody>,
) -> HttpResult<Json<UserProfileBody>> {
    let update = &app.profiles.update_profile;
    let user = update.execute(&actor, &actor.user_id, body.into()).await?;
    Ok(Json(user.into()))
}
