//! Runs new migrations on the database in `DATABASE_URL`.

use std::process::ExitCode;

use backend_http::{container::migrate, settings::database_url_from_env};

#[tokio::main]
async fn main() -> ExitCode {
    tracing_subscriber::fmt()
        .without_time()
        .with_target(false)
        .init();
    match run().await {
        Ok(()) => {
            tracing::info!("the database is up to date");
            ExitCode::SUCCESS
        }
        Err(error) => {
            tracing::error!("{error}");
            ExitCode::FAILURE
        }
    }
}

async fn run() -> Result<(), Box<dyn std::error::Error>> {
    migrate(&database_url_from_env()?).await?;
    Ok(())
}
