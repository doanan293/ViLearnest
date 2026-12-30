//! Tests of the API over HTTP that need no database.

#![cfg(test)]

mod health;
mod problem;

use api_http::{container::Container, router::router, settings::Settings};
use axum::Router;

/// The whole API. Its database address leads nowhere.
fn app() -> Router {
    let variables = [
        ("APP_ENV", "development"),
        ("DATABASE_URL", "postgres://localhost:1/none"),
    ];
    let variables = variables.map(|(name, value)| (name.to_owned(), value.to_owned()));
    router(Container::build(&Settings::read(variables).unwrap()).unwrap())
}
