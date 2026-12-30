//! `/api/v1/storage`: uploading and deleting files.

use std::sync::Arc;

use axum::{Json, extract::State, http::StatusCode};
use backend_domain::{
    ids::UserId,
    storage::upload::{UploadInput, UploadPurpose},
};
use serde::{Deserialize, Serialize};

use utoipa::ToSchema;
use utoipa_axum::{router::OpenApiRouter, routes};

use crate::{
    container::Container, extract::json::ValidJson, problem::HttpResult, session::CurrentActor,
};

type App = State<Arc<Container>>;

/// The endpoints below `/api/v1/storage`.
#[must_use]
pub fn routes() -> OpenApiRouter<Arc<Container>> {
    OpenApiRouter::new()
        .routes(routes!(create_upload_url))
        .routes(routes!(delete_file))
}

#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "kebab-case")]
#[schema(as = UploadPurpose)]
enum Purpose {
    Avatar,
    CourseMedia,
}

#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct UploadBody {
    purpose: Purpose,
    filename: String,
    content_type: String,
    size: u64,
    user_id: Option<String>,
}

impl From<UploadBody> for UploadInput {
    fn from(body: UploadBody) -> Self {
        Self {
            purpose: match body.purpose {
                Purpose::Avatar => UploadPurpose::Avatar,
                Purpose::CourseMedia => UploadPurpose::CourseMedia,
            },
            filename: body.filename,
            content_type: body.content_type,
            size: body.size,
            user_id: body.user_id.map(UserId::new),
        }
    }
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
#[schema(as = UploadTicket)]
struct UploadTicketBody {
    upload_url: String,
    key: String,
}

#[utoipa::path(
    post,
    path = "/uploads",
    request_body = UploadBody,
    responses((status = OK, body = UploadTicketBody))
)]
async fn create_upload_url(
    State(app): App,
    CurrentActor(actor): CurrentActor,
    ValidJson(body): ValidJson<UploadBody>,
) -> HttpResult<Json<UploadTicketBody>> {
    let ticket = app
        .storage
        .create_upload_url
        .execute(&actor, &body.into())
        .await?;
    Ok(Json(UploadTicketBody {
        upload_url: ticket.url.into(),
        key: ticket.key,
    }))
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
#[schema(as = DeleteFileBody)]
struct DeleteBody {
    key: String,
}

#[utoipa::path(
    delete,
    path = "/files",
    request_body = DeleteBody,
    responses((status = NO_CONTENT))
)]
async fn delete_file(
    State(app): App,
    CurrentActor(actor): CurrentActor,
    ValidJson(body): ValidJson<DeleteBody>,
) -> HttpResult<StatusCode> {
    app.storage.delete_file.execute(&actor, &body.key).await?;
    Ok(StatusCode::NO_CONTENT)
}
