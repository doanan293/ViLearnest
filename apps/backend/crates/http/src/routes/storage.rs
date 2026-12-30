//! `/api/v1/storage`: uploading and deleting files.

use std::sync::Arc;

use axum::{
    Json, Router,
    extract::State,
    http::StatusCode,
    routing::{delete, post},
};
use backend_domain::{
    ids::UserId,
    storage::upload::{UploadInput, UploadPurpose},
};
use serde::{Deserialize, Serialize};

use crate::{
    container::Container, extract::json::ValidJson, problem::HttpResult, session::CurrentActor,
};

type App = State<Arc<Container>>;

/// The endpoints below `/api/v1/storage`.
pub fn routes() -> Router<Arc<Container>> {
    Router::new()
        .route("/uploads", post(create_upload_url))
        .route("/files", delete(delete_file))
}

#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
enum Purpose {
    Avatar,
    CourseMedia,
}

#[derive(Deserialize)]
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

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct UploadTicketBody {
    upload_url: String,
    key: String,
}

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

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DeleteBody {
    key: String,
}

async fn delete_file(
    State(app): App,
    CurrentActor(actor): CurrentActor,
    ValidJson(body): ValidJson<DeleteBody>,
) -> HttpResult<StatusCode> {
    app.storage.delete_file.execute(&actor, &body.key).await?;
    Ok(StatusCode::NO_CONTENT)
}
