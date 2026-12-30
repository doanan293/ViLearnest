//! HTTP layer of the ViLearnest API: routes, request and response types, error mapping, settings.

pub mod client_address;
pub mod container;
pub mod extract;
pub mod openapi;
mod openapi_limits;
pub mod origin;
pub mod problem;
pub mod rate_limit;
pub mod router;
pub mod routes;
pub mod session;
pub mod settings;
