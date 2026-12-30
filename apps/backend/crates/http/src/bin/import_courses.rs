//! Imports the courses that `npm run sample-courses:prepare` wrote. Reads the settings of the server.

use std::{path::PathBuf, process::ExitCode};

use backend_http::{
    container::{ImportTool, StartError, describe},
    settings::{Settings, check_database_host},
};
use clap::Parser;

/// Imports prepared courses. A course that somebody has is never replaced.
#[derive(Parser)]
struct Options {
    /// The host in `DATABASE_URL`, to show that you know which database this changes
    #[arg(long)]
    database_host: String,
    /// The email address of the user that the courses belong to
    #[arg(long)]
    author: String,
    /// The folder with the prepared courses
    #[arg(long, default_value = "apps/backend/sample-courses")]
    folder: PathBuf,
    /// Prices, levels and chapters of the courses
    #[arg(long, default_value = "apps/backend/scripts/sample-courses.json")]
    decisions: PathBuf,
}

#[tokio::main]
async fn main() -> ExitCode {
    tracing_subscriber::fmt()
        .without_time()
        .with_target(false)
        .init();
    match run(Options::parse()).await {
        Ok(0) => ExitCode::SUCCESS,
        Ok(failures) => {
            tracing::error!("{failures} course(s) were not imported");
            ExitCode::FAILURE
        }
        Err(error) => {
            tracing::error!("{error}");
            ExitCode::FAILURE
        }
    }
}

/// Goes on after a course that fails, and returns how many did.
async fn run(options: Options) -> Result<usize, StartError> {
    let settings = Settings::from_env()?;
    check_database_host(&settings.database_url, &options.database_host)?;
    let tool = ImportTool::new(&settings, options.folder, &options.decisions)?;
    let mut failures = 0;
    for name in &tool.names {
        if !import(&tool, name, &options.author).await {
            failures += 1;
        }
    }
    Ok(failures)
}

/// Imports one course and says how it went.
async fn import(tool: &ImportTool, name: &str, author: &str) -> bool {
    let result = tool.import_course.execute(name, author).await;
    let line = match &result {
        Ok(()) => format!("{name}: imported"),
        Err(error) => format!("{name}: {}", describe(error)),
    };
    tracing::info!("{line}");
    result.is_ok()
}
