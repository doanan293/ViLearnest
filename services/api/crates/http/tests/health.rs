//! The health endpoint that the host calls.

use api_http::router::router;
use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use tower::ServiceExt;

#[tokio::test]
async fn health_answers_no_content() {
    let request = Request::get("/health").body(Body::empty()).unwrap();

    let response = router().oneshot(request).await.unwrap();

    assert_eq!(response.status(), StatusCode::NO_CONTENT);
}
