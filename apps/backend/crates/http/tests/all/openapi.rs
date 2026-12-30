//! The description of the API.

use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
};

use backend_http::{openapi::document, problem::CODES};
use serde_json::Value;

fn api() -> Value {
    serde_json::to_value(document()).unwrap()
}

/// Calls `check` with "METHOD address" and the operation.
fn each_operation(mut check: impl FnMut(&str, &Value)) {
    let api = api();
    let mut count = 0;
    for (path, item) in api["paths"].as_object().unwrap() {
        for (method, operation) in item.as_object().unwrap() {
            check(&format!("{method} {path}"), operation);
            count += 1;
        }
    }
    assert!(count > 40, "{count}");
}

/// The text of every source file, without the settings, whose names look like codes.
fn sources(folder: &Path, text: &mut String) {
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            sources(&path, text);
        } else if !path.ends_with("settings.rs") && !path.ends_with("http/src/problem.rs") {
            text.push_str(&fs::read_to_string(path).unwrap());
        }
    }
}

fn check_answer(name: &str, status: &str, content: &Value) {
    match status {
        "204" | "303" => assert_eq!(content, &Value::Null, "{name}"),
        "200" | "201" => {
            assert_ne!(content["application/json"]["schema"], Value::Null, "{name}");
        }
        _ => {
            let schema = &content["application/problem+json"]["schema"];
            assert_eq!(schema["$ref"], "#/components/schemas/Problem", "{name}");
        }
    }
}

#[test]
fn every_operation_has_a_name_an_answer_and_errors() {
    let mut names = BTreeSet::new();
    each_operation(|name, operation| {
        let id = operation["operationId"].as_str().unwrap().to_owned();
        assert!(names.insert(id), "{name} has a name that is taken");
        assert_eq!(operation["tags"].as_array().unwrap().len(), 1, "{name}");
        let responses = operation["responses"].as_object().unwrap();
        for (status, response) in responses {
            check_answer(name, status, &response["content"]);
        }
        assert!(responses.contains_key("500"), "{name}");
        assert!(
            responses
                .keys()
                .any(|status| status.starts_with(['2', '3']))
        );
        let has_body = operation.get("requestBody").is_some();
        assert!(!has_body || responses.contains_key("400"), "{name}");
        if name.contains("/admin/") {
            let has_both = responses.contains_key("401") && responses.contains_key("403");
            assert!(has_both, "{name}");
        }
    });
}

#[test]
fn addresses_are_written_as_clients_send_them() {
    each_operation(|name, operation| {
        assert!(!name.ends_with('/'), "{name}");
        let parameters = operation["parameters"].as_array();
        let in_path = parameters
            .into_iter()
            .flatten()
            .filter(|one| one["in"] == "path");
        let names: Vec<_> = in_path
            .map(|one| format!("{{{}}}", one["name"].as_str().unwrap()))
            .collect();
        assert_eq!(names.len(), name.matches('{').count(), "{name}");
        assert!(
            names.iter().all(|parameter| name.contains(parameter)),
            "{name}"
        );
    });
}

#[test]
fn answers_have_every_field_and_requests_refuse_others() {
    let api = api();
    let schemas = &api["components"]["schemas"];
    let required = |name: &str| schemas[name]["required"].as_array().unwrap().len();
    let lesson = schemas["LessonPage"]["properties"].as_object().unwrap();
    assert_eq!(required("LessonPage"), lesson.len());
    assert_eq!(schemas["ProfileBody"]["additionalProperties"], false);
    assert_eq!(
        schemas["ProfileBody"]["required"],
        serde_json::json!(["name"])
    );
}

#[test]
fn the_list_of_codes_is_complete() {
    let mut text = String::new();
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    for name in ["domain", "application", "infra", "http"] {
        sources(&crates.join(name).join("src"), &mut text);
    }
    // Every second piece between quotation marks is a string.
    let is_code = |piece: &&str| {
        piece.contains('_')
            && !piece.starts_with("CARGO_")
            && piece.chars().all(|c| c.is_ascii_uppercase() || c == '_')
    };
    let used: BTreeSet<&str> = text.split('"').filter(is_code).collect();
    let known: BTreeSet<&str> = CODES.iter().copied().collect();
    let here = BTreeSet::from(["METHOD_NOT_ALLOWED", "ROUTE_NOT_FOUND"]);
    assert_eq!(used.union(&here).copied().collect::<BTreeSet<_>>(), known);
}

/// Two types with one name would silently share one description.
#[test]
fn described_types_have_different_names() {
    let mut text = String::new();
    sources(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("src/routes"),
        &mut text,
    );
    let mut names = BTreeMap::new();
    for item in text.split("ToSchema)]").skip(1) {
        let declared = item
            .split_once("struct ")
            .into_iter()
            .chain(item.split_once("enum "))
            .min_by_key(|(before, _)| before.len());
        let (before, after) = declared.unwrap();
        let name = before.split_once("(as = ").map_or(after, |(_, name)| name);
        let end = name.find(|c: char| !c.is_alphanumeric()).unwrap();
        *names.entry(&name[..end]).or_insert(0) += 1;
    }
    assert!(names.len() > 30, "{names:?}");
    names.retain(|_, count| *count > 1);
    assert_eq!(names, BTreeMap::new());
}
