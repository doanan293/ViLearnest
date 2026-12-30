//! No admin endpoint lets anybody else in.

use axum::http::{Method, StatusCode};
use serde_json::{Value, json};
use sqlx::PgPool;

use crate::{contract::API, support::Api};

/// Every admin endpoint with a body that it would accept.
fn endpoints() -> Vec<(Method, &'static str, Value)> {
    let course = json!({
        "titleEn": "A", "fileKey": "a", "price": 0, "duration": 0, "level": "Beginner",
        "category": "a", "slug": "a", "status": "Draft",
    });
    let name = json!({ "nameEn": "A" });
    let order = json!({ "items": [{ "id": "x", "position": 1 }] });
    vec![
        (Method::GET, "/courses", Value::Null),
        (Method::POST, "/courses", course.clone()),
        (Method::GET, "/courses/recent", Value::Null),
        (Method::GET, "/courses/x", Value::Null),
        (Method::PUT, "/courses/x", course),
        (Method::DELETE, "/courses/x", Value::Null),
        (Method::POST, "/courses/x/chapters", name.clone()),
        (Method::PUT, "/courses/x/chapters/order", order.clone()),
        (Method::DELETE, "/chapters/x", Value::Null),
        (Method::POST, "/chapters/x/lessons", name.clone()),
        (Method::PUT, "/chapters/x/lessons/order", order),
        (Method::GET, "/lessons/x", Value::Null),
        (Method::PUT, "/lessons/x", name),
        (Method::GET, "/users", Value::Null),
        (Method::GET, "/users/x/profile", Value::Null),
        (Method::PUT, "/users/x/profile", json!({ "name": "A" })),
        (Method::GET, "/dashboard/stats", Value::Null),
        (Method::GET, "/dashboard/enrollment-stats", Value::Null),
        (Method::DELETE, "/lessons/x", Value::Null),
    ]
}

#[sqlx::test(migrations = "../../migrations")]
async fn visitors_and_learners_are_kept_out(pool: PgPool) {
    let api = Api::new(pool);
    api.add_user().await;
    let mut visitor = api.browser();
    let mut learner = api.browser();
    learner.sign_in().await.expect(StatusCode::NO_CONTENT);
    for (method, path, body) in endpoints() {
        let path = format!("/api/v1/admin{path}");
        let answer = visitor.request(method.clone(), &path, body.clone()).await;
        answer.expect_problem(401, "SESSION_REQUIRED");
        let answer = learner.request(method, &path, body).await;
        answer.expect_problem(403, "ADMIN_REQUIRED");
    }
}

#[test]
fn the_list_has_every_admin_endpoint() {
    let paths = API["paths"].as_object().unwrap().iter();
    let admin = paths.filter(|(path, _)| path.starts_with("/api/v1/admin/"));
    let count: usize = admin.map(|(_, item)| item.as_object().unwrap().len()).sum();
    assert_eq!(endpoints().len(), count);
}
