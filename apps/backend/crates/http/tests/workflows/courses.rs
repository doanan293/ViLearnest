//! An admin builds a course, visitors look at it and a learner works through it.

use axum::http::{Method, StatusCode};
use serde_json::{Value, json};
use sqlx::PgPool;

use crate::support::{Api, Browser};

/// Descriptions are documents of the editor.
const LONG: &str = r#"{"type":"doc","content":[{"type":"text","text":"Long"}]}"#;
const COURSES: &str = "/api/v1/admin/courses";

fn course(slug: &str) -> Value {
    json!({
        "titleEn": "Rust", "titleVi": "Rust cho người mới", "smallDescriptionEn": "Short",
        "descriptionEn": LONG, "fileKey": "courses/rust.png", "price": 99, "duration": 10,
        "level": "Beginner", "category": "Development", "slug": slug, "status": "Published",
    })
}

fn id(value: &Value) -> String {
    value["id"].as_str().unwrap().to_owned()
}

fn keys(value: &Value) -> Vec<&str> {
    value
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect()
}

/// An admin and a course with one chapter and two lessons.
struct School {
    api: Api,
    admin: Browser,
    course: String,
    chapter: String,
    lessons: [String; 2],
}

impl School {
    async fn new(pool: PgPool) -> Self {
        let api = Api::new(pool);
        let mut admin = api.admin().await;
        let course = id(&admin
            .post(COURSES, course("rust"))
            .await
            .expect(StatusCode::CREATED)
            .body);
        let path = format!("{COURSES}/{course}/chapters");
        let body = json!({ "nameEn": "Basics", "nameVi": "Cơ bản" });
        let chapter = id(&admin
            .post(&path, body)
            .await
            .expect(StatusCode::CREATED)
            .body);
        let path = format!("/api/v1/admin/chapters/{chapter}/lessons");
        let mut lesson = async |name: &str| {
            let answer = admin.post(&path, json!({ "nameVi": name })).await;
            id(&answer.expect(StatusCode::CREATED).body)
        };
        let lessons = [lesson("Một").await, lesson("Hai").await];
        Self {
            api,
            admin,
            course,
            chapter,
            lessons,
        }
    }

    async fn enroll_admin(&self) {
        self.api
            .execute(
                r#"INSERT INTO "Enrollment" (id, "amountMinor", status, "userId", "courseId")
                   SELECT 'e', 9900, 'Active', u.id, c.id FROM "user" u, "Course" c"#,
            )
            .await;
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn visitors_see_published_courses_without_their_contents(pool: PgPool) {
    let mut school = School::new(pool).await;
    let mut draft = course("secret");
    draft["status"] = json!("Draft");
    school
        .admin
        .post(COURSES, draft)
        .await
        .expect(StatusCode::CREATED);
    let mut visitor = school.api.browser();
    let listed = visitor
        .get("/api/v1/courses?locale=vi")
        .await
        .expect(StatusCode::OK)
        .body;
    assert_eq!(
        listed,
        json!([{
            "id": school.course, "title": "Rust cho người mới", "smallDescription": "Short",
            "fileKey": "courses/rust.png", "price": 99, "duration": 10, "level": "Beginner",
            "category": "Development", "slug": "rust",
        }])
    );
    let page = visitor.get("/api/v1/courses/by-slug/rust?locale=fr").await;
    let page = page.expect(StatusCode::OK).body;
    assert_eq!(
        (&page["title"], &page["description"]),
        (&json!("Rust"), &json!(LONG))
    );
    assert!(
        !keys(&page)
            .iter()
            .any(|key| ["stripePriceId", "userId", "status"].contains(key))
    );
    let chapter = &page["chapters"][0];
    assert_eq!(chapter["title"], "Basics");
    let lesson = json!({ "id": school.lessons[0], "title": "Một", "position": 1 });
    assert_eq!(chapter["lessons"][0], lesson);
    let hidden = visitor.get("/api/v1/courses/by-slug/secret").await;
    hidden.expect_problem(404, "COURSE_NOT_FOUND");
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_learner_works_through_a_course(pool: PgPool) {
    let mut school = School::new(pool).await;
    let sidebar = "/api/v1/courses/by-slug/rust/sidebar?locale=vi";
    let lesson = format!("/api/v1/lessons/{}", school.lessons[0]);
    let done = format!("{lesson}/completion");
    for path in [sidebar, &lesson] {
        school
            .api
            .browser()
            .get(path)
            .await
            .expect_problem(401, "SESSION_REQUIRED");
        school.admin.get(path).await.expect(StatusCode::OK);
    }
    // From here on a learner.
    school.api.execute(r#"UPDATE "user" SET role = NULL"#).await;
    for path in [sidebar, &lesson] {
        school
            .admin
            .get(path)
            .await
            .expect_problem(403, "NOT_ENROLLED");
    }
    let refused = school.admin.request(Method::PUT, &done, json!({})).await;
    refused.expect_problem(403, "NOT_ENROLLED");

    school.enroll_admin().await;
    school
        .api
        .execute(r#"UPDATE "Course" SET status = 'Archived'"#)
        .await;
    for _ in 0..2 {
        let answer = school.admin.request(Method::PUT, &done, json!({})).await;
        answer.expect(StatusCode::NO_CONTENT);
    }
    let course = school.admin.get(sidebar).await.expect(StatusCode::OK).body;
    let chapter = &course["chapters"][0];
    assert_eq!(chapter["title"], "Cơ bản");
    let completed = [
        &chapter["lessons"][0]["completed"],
        &chapter["lessons"][1]["completed"],
    ];
    assert_eq!(completed, [&json!(true), &json!(false)]);
    let page = school
        .admin
        .get(&format!("{lesson}?locale=vi"))
        .await
        .expect(StatusCode::OK)
        .body;
    assert_eq!(
        page,
        json!({
            "id": school.lessons[0], "title": "Một", "description": null, "thumbnailKey": null,
            "videoKey": null, "position": 1, "completed": true,
            "chapter": { "id": school.chapter, "title": "Cơ bản" },
            "course": { "id": school.course, "title": "Rust cho người mới", "slug": "rust" },
        })
    );
    school
        .admin
        .get("/api/v1/lessons/nothing")
        .await
        .expect_problem(404, "LESSON_NOT_FOUND");
}

#[sqlx::test(migrations = "../../migrations")]
async fn an_admin_edits_a_course(pool: PgPool) {
    let mut school = School::new(pool).await;
    let admin = &mut school.admin;
    let path = format!("{COURSES}/{}?locale=vi", school.course);
    let mut change = course("rust-2");
    change["titleVi"] = json!("");
    let answer = admin.request(Method::PUT, &path, change).await;
    let body = answer.expect(StatusCode::OK).body;
    let titles = [
        &body["title"],
        &body["titleEn"],
        &body["titleVi"],
        &body["slug"],
    ];
    assert_eq!(
        titles,
        [
            &json!("Rust"),
            &json!("Rust"),
            &Value::Null,
            &json!("rust-2")
        ]
    );
    assert_eq!(admin.get(&path).await.expect(StatusCode::OK).body, body);
    admin
        .post(COURSES, course("rust-2"))
        .await
        .expect_problem(409, "COURSE_SLUG_TAKEN");

    let lesson = format!("/api/v1/admin/lessons/{}", school.lessons[0]);
    let change = json!({ "nameEn": "One", "descriptionVi": LONG, "videoKey": "courses/a.mp4" });
    let answer = admin.request(Method::PUT, &lesson, change).await;
    let body = answer.expect(StatusCode::OK).body;
    assert_eq!(
        body,
        json!({
            "id": school.lessons[0], "chapterId": school.chapter, "title": "One",
            "titleEn": "One", "titleVi": "Một", "descriptionEn": null, "descriptionVi": LONG,
            "thumbnailKey": null, "videoKey": "courses/a.mp4", "position": 1,
        })
    );
    assert_eq!(admin.get(&lesson).await.expect(StatusCode::OK).body, body);
}

#[sqlx::test(migrations = "../../migrations")]
async fn an_admin_reorders_and_deletes(pool: PgPool) {
    let mut school = School::new(pool).await;
    let admin = &mut school.admin;
    let [first, second] = &school.lessons;
    let order = format!("/api/v1/admin/chapters/{}/lessons/order", school.chapter);
    let swap =
        json!({ "items": [{ "id": first, "position": 2 }, { "id": second, "position": 1 }] });
    admin
        .request(Method::PUT, &order, swap)
        .await
        .expect(StatusCode::NO_CONTENT);
    let taken = json!({ "items": [{ "id": first, "position": 1 }] });
    admin
        .request(Method::PUT, &order, taken)
        .await
        .expect_problem(400, "INVALID_ORDER");
    let path = format!("{COURSES}/{}", school.course);
    let body = admin.get(&path).await.expect(StatusCode::OK).body;
    assert_eq!(body["chapters"][0]["lessons"][0]["id"], json!(second));
    let order = format!("{path}/chapters/order");
    let same = json!({ "items": [{ "id": school.chapter, "position": 1 }] });
    admin
        .request(Method::PUT, &order, same)
        .await
        .expect(StatusCode::NO_CONTENT);

    for (path, code) in [
        (format!("/api/v1/admin/lessons/{first}"), "LESSON_NOT_FOUND"),
        (
            format!("/api/v1/admin/chapters/{}", school.chapter),
            "CHAPTER_NOT_FOUND",
        ),
        (path, "COURSE_NOT_FOUND"),
    ] {
        let answer = admin.request(Method::DELETE, &path, json!({})).await;
        answer.expect(StatusCode::NO_CONTENT);
        let answer = admin.request(Method::DELETE, &path, json!({})).await;
        answer.expect_problem(404, code);
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn unknown_and_impossible_values_are_refused(pool: PgPool) {
    let mut school = School::new(pool).await;
    for (field, value) in [
        ("stripePriceId", json!("price_1")),
        ("price", json!(9.5)),
        ("level", json!("Expert")),
        ("slug", Value::Null),
    ] {
        let mut body = course("new");
        body[field] = value;
        school
            .admin
            .post(COURSES, body)
            .await
            .expect_problem(400, "VALIDATION_ERROR");
    }
    for (field, code) in [
        ("titleEn", "TITLE_REQUIRED"),
        ("category", "INVALID_COURSE"),
        ("slug", "INVALID_COURSE"),
    ] {
        let mut body = course("new");
        body["titleVi"] = Value::Null;
        body[field] = json!(" ");
        school
            .admin
            .post(COURSES, body)
            .await
            .expect_problem(400, code);
    }
}
