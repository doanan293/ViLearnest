//! Adds the texts in `course-translations.json` to stored courses.

use std::{path::PathBuf, process::ExitCode};

use backend_application::imports::apply_translations::{TranslationOptions, TranslationReport};
use backend_domain::imports::translations::TextChange;
use backend_http::{
    container::{StartError, apply_translations},
    settings::{check_database_host, database_url_from_env},
};
use clap::Parser;

const LONGEST_SHOWN: usize = 60;

/// Adds missing translations of courses. What an admin wrote stays.
#[derive(Parser)]
struct Options {
    /// The host in `DATABASE_URL`, to show that you know which database this changes
    #[arg(long)]
    database_host: String,
    /// Only show what would change
    #[arg(long)]
    dry_run: bool,
    /// Also replace texts that are there
    #[arg(long)]
    overwrite: bool,
    /// The texts
    #[arg(long, default_value = "apps/backend/scripts/course-translations.json")]
    file: PathBuf,
}

#[tokio::main]
async fn main() -> ExitCode {
    tracing_subscriber::fmt()
        .without_time()
        .with_target(false)
        .init();
    match run(Options::parse()).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            tracing::error!("{error}");
            ExitCode::FAILURE
        }
    }
}

async fn run(options: Options) -> Result<(), StartError> {
    let database_url = database_url_from_env()?;
    check_database_host(&database_url, &options.database_host)?;
    let how = TranslationOptions {
        is_dry_run: options.dry_run,
        is_overwriting: options.overwrite,
    };
    let report = apply_translations(&database_url, &options.file, how).await?;
    for line in lines(&report, options.dry_run) {
        tracing::info!("{line}");
    }
    Ok(())
}

fn lines(report: &TranslationReport, is_dry_run: bool) -> Vec<String> {
    let skipped = report.skipped.iter().map(describe);
    let skipped = skipped.map(|change| format!("edited in the meantime, left alone: {change}"));
    let count = report.planned.len() - report.skipped.len();
    let end = if is_dry_run {
        "planned, nothing written"
    } else {
        "written"
    };
    let planned = report.planned.iter().map(describe);
    planned
        .chain(skipped)
        .chain([format!("{count} change(s) {end}")])
        .collect()
}

fn describe(change: &TextChange) -> String {
    let shorten = |text: &str| text.chars().take(LONGEST_SHOWN).collect::<String>();
    let from = change
        .from
        .as_deref()
        .map_or_else(|| "(empty)".to_owned(), shorten);
    let (place, column) = (change.place, change.column);
    format!(
        "{place:?} {} {column:?}: {from} -> {}",
        change.id,
        shorten(&change.to)
    )
}
