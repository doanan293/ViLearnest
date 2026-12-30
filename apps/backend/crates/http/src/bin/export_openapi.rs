//! `export_openapi` writes `apps/backend/openapi.json`. With `--check` it only says whether the
//! file is up to date.

use std::{fs, path::Path, process::ExitCode};

use backend_http::openapi::document;

const FILE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../openapi.json");

fn main() -> ExitCode {
    tracing_subscriber::fmt()
        .without_time()
        .with_target(false)
        .init();
    match run(std::env::args().any(|argument| argument == "--check")) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            tracing::error!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn run(is_check: bool) -> Result<(), Box<dyn std::error::Error>> {
    let text = document().to_pretty_json()? + "\n";
    if !is_check {
        fs::write(Path::new(FILE), text)?;
    } else if fs::read_to_string(FILE).unwrap_or_default() != text {
        return Err("openapi.json is out of date: run `npm run openapi`".into());
    }
    Ok(())
}
