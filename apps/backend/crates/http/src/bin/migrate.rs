//! `migrate`, `migrate --check` or `migrate --adopt`, on the database in `DATABASE_URL`.

use std::process::ExitCode;

use backend_http::{
    container::{MigrateMode, migrate},
    settings::database_url_from_env,
};

#[tokio::main]
async fn main() -> ExitCode {
    tracing_subscriber::fmt()
        .without_time()
        .with_target(false)
        .init();
    match run(std::env::args().skip(1).collect()).await {
        Ok(message) => {
            tracing::info!("{message}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            tracing::error!("{error}");
            ExitCode::FAILURE
        }
    }
}

async fn run(arguments: Vec<String>) -> Result<&'static str, Box<dyn std::error::Error>> {
    let arguments: Vec<&str> = arguments.iter().map(String::as_str).collect();
    let (mode, message) = match arguments.as_slice() {
        [] => (MigrateMode::Run, "the database is up to date"),
        ["--check"] => (
            MigrateMode::Check,
            "ready to be adopted, or adopted already",
        ),
        ["--adopt"] => (MigrateMode::Adopt, "adopted: now run `migrate`"),
        _ => return Err("usage: migrate [--check | --adopt]".into()),
    };
    migrate(&database_url_from_env()?, mode).await?;
    Ok(message)
}
