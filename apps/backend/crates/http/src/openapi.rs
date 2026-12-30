//! The description of the API that clients are generated from. Handlers describe themselves; this
//! adds what follows from the rules of the API, so that nobody has to repeat it.

use std::collections::BTreeSet;

use utoipa::{
    PartialSchema,
    openapi::{
        Components, Content, InfoBuilder, ObjectBuilder, OpenApi, PathItem, Ref, RefOr, Required,
        Response, ResponseBuilder, Schema, SecurityRequirement, Type,
        path::{Operation, Parameter, ParameterBuilder, ParameterIn},
        schema::AdditionalProperties,
        security::{ApiKey, ApiKeyValue, SecurityScheme},
    },
};
use utoipa_axum::router::OpenApiRouter;

use crate::{
    openapi_limits,
    problem::ProblemBody,
    router::{browser_routes, limited_routes, open_routes},
};

const SESSION: &str = "session";
const PROBLEM: &str = "Problem";

/// Describes every endpoint.
#[must_use]
pub fn document() -> OpenApi {
    let limited = OpenApiRouter::new().merge(limited_routes()).into_openapi();
    let limited: BTreeSet<String> = limited.paths.paths.into_keys().collect();
    let mut document = OpenApiRouter::new()
        .merge(open_routes())
        .merge(limited_routes())
        .merge(browser_routes())
        .into_openapi();
    document.info = InfoBuilder::new()
        .title("ViLearnest API")
        .version("1")
        .build();
    for (path, item) in &mut document.paths.paths {
        let is_limited = limited.contains(path);
        for (operation, is_change) in operations(item) {
            complete(operation, path, is_change);
            if is_limited {
                add_error(operation, "429", "Too many tries");
            }
            describe_errors(operation);
        }
    }
    let components = document.components.get_or_insert_with(Components::new);
    for schema in components.schemas.values_mut() {
        if let RefOr::T(schema) = schema {
            require_all(schema);
        }
    }
    openapi_limits::describe(components);
    components
        .schemas
        .insert(PROBLEM.to_owned(), ProblemBody::schema());
    let cookie = ApiKeyValue::with_description("__Host-session", "Set by signing in");
    components.add_security_scheme(SESSION, SecurityScheme::ApiKey(ApiKey::Cookie(cookie)));
    document
}

/// The operations at one address, and whether each of them changes something.
fn operations(item: &mut PathItem) -> impl Iterator<Item = (&mut Operation, bool)> {
    [
        (item.get.as_mut(), false),
        (item.post.as_mut(), true),
        (item.put.as_mut(), true),
        (item.delete.as_mut(), true),
    ]
    .into_iter()
    .filter_map(|(operation, is_change)| Some((operation?, is_change)))
}

/// Adds the parameters and errors that follow from the address and the kind of request.
fn complete(operation: &mut Operation, path: &str, is_change: bool) {
    let names = path
        .split('/')
        .filter_map(|part| part.strip_prefix('{')?.strip_suffix('}'));
    let parameters: Vec<RefOr<Parameter>> = names.map(path_parameter).map(RefOr::T).collect();
    if !parameters.is_empty() {
        add_error(operation, "404", "There is nothing with this id");
        operation
            .parameters
            .get_or_insert_default()
            .extend(parameters);
    }
    operation.tags = Some(vec![tag(path)]);
    if operation.request_body.is_some() {
        add_error(operation, "400", "The request has the wrong form");
    }
    if operation.security.is_none() {
        operation.security = Some(vec![SecurityRequirement::new(SESSION, [""; 0])]);
        add_error(operation, "401", "Nobody is signed in");
    }
    let is_from_browser = !path.starts_with("/api/v1/webhooks/");
    if is_change && is_from_browser || path.starts_with("/api/v1/admin/") {
        add_error(operation, "403", "The user or the website may not do this");
    }
    add_error(operation, "500", "Something went wrong on our side");
    add_error(operation, "503", "A service that we need does not answer");
}

fn path_parameter(name: &str) -> Parameter {
    ParameterBuilder::new()
        .name(name)
        .parameter_in(ParameterIn::Path)
        .required(Required::True)
        .schema(Some(ObjectBuilder::new().schema_type(Type::String)))
        .build()
}

/// The feature, from the part of the address behind the version.
fn tag(path: &str) -> String {
    let path = path.strip_prefix("/api/v1/").unwrap_or(path);
    let name = path.trim_start_matches('/').split('/').next();
    name.unwrap_or_default().to_owned()
}

/// Leaves an error alone that the handler describes itself.
fn add_error(operation: &mut Operation, status: &str, description: &str) {
    operation
        .responses
        .responses
        .entry(status.to_owned())
        .or_insert_with(|| {
            ResponseBuilder::new()
                .description(description)
                .build()
                .into()
        });
}

/// Every error has the same form.
fn describe_errors(operation: &mut Operation) {
    for (status, response) in &mut operation.responses.responses {
        if let RefOr::T(Response { content, .. }) = response
            && status.starts_with(['4', '5'])
        {
            let problem = Content::new(Some(Ref::from_schema_name(PROBLEM)));
            content.insert("application/problem+json".to_owned(), problem.into());
        }
    }
}

/// Answers always contain every field, empty ones as `null`. Requests may leave those out, and are
/// the types that refuse unknown fields.
fn require_all(schema: &mut Schema) {
    match schema {
        Schema::Object(object) => {
            let is_request = matches!(
                object.additional_properties.as_deref(),
                Some(AdditionalProperties::FreeForm(false))
            );
            if !is_request {
                object.required = object.properties.keys().cloned().collect();
            }
        }
        Schema::AllOf(parts) => parts.items.iter_mut().for_each(require_part),
        Schema::OneOf(parts) => parts.items.iter_mut().for_each(require_part),
        _ => {}
    }
}

fn require_part(part: &mut RefOr<Schema>) {
    if let RefOr::T(schema) = part {
        require_all(schema);
    }
}
