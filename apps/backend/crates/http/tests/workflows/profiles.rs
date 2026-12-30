//! Profiles, files and the dashboard over HTTP.

use axum::http::{Method, StatusCode};
use serde_json::{Value, json};
use sqlx::PgPool;

use crate::support::{Api, Browser, EMAIL};

const ME: &str = "/api/v1/profile/me";

async fn learner(api: &Api) -> (Browser, String) {
    api.add_user().await;
    let mut browser = api.browser();
    browser.sign_in().await.expect(StatusCode::NO_CONTENT);
    let me = browser.get(ME).await.expect(StatusCode::OK).body;
    (browser, me["id"].as_str().unwrap().to_owned())
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_user_edits_their_profile(pool: PgPool) {
    let api = Api::new(pool);
    api.browser()
        .get(ME)
        .await
        .expect_problem(401, "SESSION_REQUIRED");
    let (mut browser, id) = learner(&api).await;
    let me = browser.get(ME).await.expect(StatusCode::OK).body;
    assert_eq!((&me["email"], &me["role"]), (&json!(EMAIL), &json!("user")));
    assert_eq!(me["profile"], Value::Null);
    assert!(me["createdAt"].as_str().unwrap().ends_with('Z'));
    let picture = format!("avatars/{id}/1.png");
    let body = json!({
        "name": " An ", "image": picture, "dateOfBirth": "2000-02-29", "gender": "Female",
        "githubUrl": "github.com/an", "phoneNumber": null, "bio": "",
    });
    let answer = browser
        .request(Method::PUT, ME, body)
        .await
        .expect(StatusCode::OK)
        .body;
    assert_eq!(
        (&answer["name"], &answer["image"]),
        (&json!("An"), &json!(picture))
    );
    let profile = &answer["profile"];
    assert_eq!(profile["dateOfBirth"], "2000-02-29");
    assert_eq!(profile["githubUrl"], "https://github.com/an");
    assert_eq!(
        (&profile["bio"], &profile["phoneVerified"]),
        (&Value::Null, &json!(false))
    );
    assert_eq!(browser.get(ME).await.expect(StatusCode::OK).body, answer);
    for (field, value, code) in [
        ("image", "courses/a.png", "AVATAR_NOT_ALLOWED"),
        ("dateOfBirth", "2999-01-01", "INVALID_PROFILE"),
        ("role", "admin", "VALIDATION_ERROR"),
    ] {
        let mut body = json!({ "name": "An" });
        body[field] = json!(value);
        browser
            .request(Method::PUT, ME, body)
            .await
            .expect_problem(400, code);
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn an_admin_looks_after_users(pool: PgPool) {
    let api = Api::new(pool);
    let mut admin = api.admin().await;
    api.execute(r#"INSERT INTO "user" (id, name, email) VALUES ('bo', 'Bo', 'bo@example.com')"#)
        .await;
    let path = "/api/v1/admin/users/bo/profile";
    let body = json!({ "name": "Bình", "phoneNumber": "0901234567" });
    let answer = admin
        .request(Method::PUT, path, body)
        .await
        .expect(StatusCode::OK)
        .body;
    assert_eq!(admin.get(path).await.expect(StatusCode::OK).body, answer);
    let users = admin
        .get("/api/v1/admin/users")
        .await
        .expect(StatusCode::OK)
        .body;
    let bo = users
        .as_array()
        .unwrap()
        .iter()
        .find(|user| user["id"] == "bo")
        .unwrap();
    assert_eq!(
        (&bo["name"], &bo["phoneNumber"]),
        (&json!("Bình"), &json!("0901234567"))
    );
    let missing = admin.get("/api/v1/admin/users/x/profile").await;
    missing.expect_problem(404, "USER_NOT_FOUND");
    let stats = admin
        .get("/api/v1/admin/dashboard/stats")
        .await
        .expect(StatusCode::OK)
        .body;
    let expected = json!({
        "signups": 2, "customers": 0, "courses": 0, "lessons": 0,
    });
    assert_eq!(stats, expected);
    let days = admin.get("/api/v1/admin/dashboard/enrollment-stats").await;
    assert_eq!(
        days.expect(StatusCode::OK).body.as_array().unwrap().len(),
        30
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn files_are_uploaded_and_deleted_by_their_owner(pool: PgPool) {
    let api = Api::new(pool);
    let (mut browser, id) = learner(&api).await;
    let uploads = "/api/v1/storage/uploads";
    let mut upload = json!({
        "purpose": "avatar", "filename": "me.png", "contentType": "image/png", "size": 5,
    });
    let stranger = api.browser().post(uploads, upload.clone()).await;
    stranger.expect_problem(401, "SESSION_REQUIRED");
    let ticket = browser
        .post(uploads, upload.clone())
        .await
        .expect(StatusCode::OK)
        .body;
    let key = ticket["key"].as_str().unwrap();
    assert!(key.starts_with(&format!("avatars/{id}/")) && key.ends_with("-me.png"));
    assert!(ticket["uploadUrl"].as_str().unwrap().contains(key));
    upload["size"] = json!(5_242_881);
    browser
        .post(uploads, upload.clone())
        .await
        .expect_problem(400, "FILE_TOO_LARGE");
    upload["purpose"] = json!("course-media");
    browser
        .post(uploads, upload)
        .await
        .expect_problem(403, "ADMIN_REQUIRED");

    let files = "/api/v1/storage/files";
    let answer = browser
        .request(Method::DELETE, files, json!({ "key": key }))
        .await;
    answer.expect(StatusCode::NO_CONTENT);
    for other in ["courses/rust.png", "avatars/other/1.png", "uploads/a.png"] {
        let answer = browser
            .request(Method::DELETE, files, json!({ "key": other }))
            .await;
        answer.expect_problem(403, "FILE_NOT_YOURS");
    }
    assert_eq!(api.deleted_files(), [key]);
}
