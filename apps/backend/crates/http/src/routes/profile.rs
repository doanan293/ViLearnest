//! `/api/v1/profile`: the profile of the signed-in user.

use std::sync::Arc;

use axum::{Json, Router, extract::State, routing::get};
use backend_domain::{
    actor::Role,
    profiles::profile::{Profile, ProfileInput, ProfileTexts, UserProfile},
};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

use crate::{
    container::Container, extract::json::ValidJson, problem::HttpResult, session::CurrentActor,
};

type App = State<Arc<Container>>;

/// The endpoints below `/api/v1/profile`.
pub fn routes() -> Router<Arc<Container>> {
    Router::new().route("/me", get(get_me).put(update_me))
}

/// The name of a role on the wire.
#[must_use]
pub fn role_name(role: Role) -> &'static str {
    match role {
        Role::Admin => "admin",
        Role::User => "user",
    }
}

/// What somebody typed. It replaces the whole profile, so a missing field becomes empty.
#[derive(Debug, Deserialize)]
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
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UserProfileBody {
    id: String,
    name: String,
    email: String,
    image: Option<String>,
    role: &'static str,
    #[serde(with = "time::serde::rfc3339")]
    created_at: OffsetDateTime,
    profile: Option<ProfileDetails>,
}

#[derive(Debug, Serialize)]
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
            role: role_name(user.role),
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

async fn get_me(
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

async fn update_me(
    State(app): App,
    CurrentActor(actor): CurrentActor,
    ValidJson(body): ValidJson<ProfileBody>,
) -> HttpResult<Json<UserProfileBody>> {
    let update = &app.profiles.update_profile;
    let user = update.execute(&actor, &actor.user_id, body.into()).await?;
    Ok(Json(user.into()))
}
