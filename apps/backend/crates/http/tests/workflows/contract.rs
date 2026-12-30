//! Compares every answer in these tests with the description of the API.

use std::sync::LazyLock;

use axum::http::{Method, StatusCode};
use backend_http::openapi::document;
use serde_json::{Value, json};

pub(crate) static API: LazyLock<Value> =
    LazyLock::new(|| serde_json::to_value(document()).unwrap());

/// Checks that the description knows this answer. Addresses that do not exist are left out.
#[track_caller]
pub(crate) fn check(method: &Method, path: &str, status: StatusCode, body: &Value) {
    let method = method.as_str().to_lowercase();
    let paths = API["paths"].as_object().unwrap();
    // `/courses/recent` wins against `/courses/{course_id}`.
    let found = paths
        .iter()
        .filter(|(template, item)| fits(template, path) && item.get(&method).is_some())
        .min_by_key(|(template, _)| template.matches('{').count());
    let Some((template, item)) = found else {
        return;
    };
    let response = &item[&method]["responses"][status.as_str()];
    assert!(
        response.is_object(),
        "{method} {template} does not mention {status}: {body}"
    );
    let Some(content) = response["content"].as_object() else {
        assert_eq!(body, &Value::Null, "{method} {template}");
        return;
    };
    let schema = &content.values().next().unwrap()["schema"];
    let schema = json!({ "allOf": [schema], "components": API["components"] });
    if let Err(error) = jsonschema::validate(&schema, body) {
        panic!(
            "{method} {template} {status}: {error} at {}",
            error.instance_path()
        );
    }
}

fn fits(template: &str, path: &str) -> bool {
    let (template, path) = (template.split('/'), path.split('/'));
    template.clone().count() == path.clone().count()
        && template
            .zip(path)
            .all(|(expected, given)| expected.starts_with('{') || expected == given)
}
