//! Files that the import tools read.

pub mod course_folder;
pub mod translation_file;

use backend_domain::error::AppError;
use serde::de::DeserializeOwned;
use std::{fs, path::Path};

/// Reads JSON. The error names the file and the place in it.
fn read_json<T: DeserializeOwned>(path: &Path) -> Result<T, AppError> {
    let text = fs::read_to_string(path).map_err(|error| unreadable(path, &error))?;
    serde_json::from_str(&text).map_err(|error| unreadable(path, &error))
}

fn unreadable(path: &Path, cause: &dyn std::error::Error) -> AppError {
    AppError::invalid_input("INVALID_COURSE", format!("{}: {cause}", path.display()))
}
