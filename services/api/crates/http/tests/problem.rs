//! Every error has the same shape and shows no internals.

#![cfg(test)]

use api_domain::error::AppError;
use api_http::{extract::json::ValidJson, problem::HttpResult, router::router};
use axum::{
    Router,
    body::Body,
    http::{Request, Response, header::CONTENT_TYPE},
    routing::{get, post},
};
use http_body_util::BodyExt;
use serde::Deserialize;
use serde_json::{Value, json};
use tower::ServiceExt;
use validator::Validate;

#[derive(Deserialize, Validate)]
#[serde(deny_unknown_fields)]
struct SignUp {
    #[validate(length(min = 8))]
    password: String,
}

async fn send(app: Router, request: Request<Body>) -> (u16, Value) {
    let response: Response<Body> = app.oneshot(request).await.unwrap();
    assert_eq!(response.headers()[CONTENT_TYPE], "application/problem+json");
    let status = response.status().as_u16();
    let body = response.into_body().collect().await.unwrap().to_bytes();
    (status, serde_json::from_slice(&body).unwrap())
}

async fn post_sign_up(body: &str) -> (u16, Value) {
    let app = Router::new().route(
        "/",
        post(
            async |ValidJson(body): ValidJson<SignUp>| -> HttpResult<String> {
                Err(AppError::conflict("REACHED", body.password).into())
            },
        ),
    );
    let request = Request::post("/").header(CONTENT_TYPE, "application/json");
    send(app, request.body(Body::from(body.to_owned())).unwrap()).await
}

#[tokio::test]
async fn each_kind_has_its_status() {
    let cases: [(u16, fn() -> AppError); 8] = [
        (400, || AppError::invalid_input("CODE", "text")),
        (401, || AppError::unauthenticated("CODE", "text")),
        (403, || AppError::forbidden("CODE", "text")),
        (404, || AppError::not_found("CODE", "text")),
        (409, || AppError::conflict("CODE", "text")),
        (429, || AppError::rate_limited("CODE", "text")),
        (503, || {
            AppError::unavailable("CODE", "text").caused_by("smtp hunter2")
        }),
        (500, || AppError::internal("password hunter2 refused")),
    ];
    for (expected, error) in cases {
        let app = Router::new().route(
            "/",
            get(async move || -> HttpResult<()> { Err(error().into()) }),
        );
        let (status, body) = send(app, Request::get("/").body(Body::empty()).unwrap()).await;
        assert_eq!(status, expected);
        assert_eq!(body["status"], expected);
        assert_eq!(
            body["code"],
            if expected == 500 {
                "INTERNAL_ERROR"
            } else {
                "CODE"
            }
        );
        assert!(!body.to_string().contains("hunter2"));
    }
}

#[tokio::test]
async fn an_unknown_route_is_a_problem() {
    let (_, body) = send(router(), Request::get("/nope").body(Body::empty()).unwrap()).await;
    assert_eq!(
        body,
        json!({
            "type": "about:blank",
            "title": "Not Found",
            "status": 404,
            "detail": "There is nothing at this address",
            "code": "ROUTE_NOT_FOUND",
        })
    );
}

#[tokio::test]
async fn a_wrong_method_is_a_problem() {
    let (status, body) = send(
        router(),
        Request::post("/health").body(Body::empty()).unwrap(),
    )
    .await;
    assert_eq!((status, &body["code"]), (405, &json!("METHOD_NOT_ALLOWED")));
}

#[tokio::test]
async fn a_body_is_checked_before_the_handler_runs() {
    let bad = [
        r#"{"password":"hunter2"}"#,
        r#"{"password":"long enough","role":"admin"}"#,
        r"{}",
        "not json",
        "",
    ];
    for body in bad {
        let (status, problem) = post_sign_up(body).await;
        assert_eq!(
            (status, &problem["code"]),
            (400, &json!("VALIDATION_ERROR")),
            "{body}"
        );
        assert!(!problem.to_string().contains("hunter2"));
    }
    let (_, reached) = post_sign_up(r#"{"password":"long enough"}"#).await;
    assert_eq!(reached["code"], "REACHED");
}
