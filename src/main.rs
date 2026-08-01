mod cli;
mod config;
mod corpus;
mod engine;
mod stats;
mod storage;
mod tui;

use anyhow::Result;
use clap::Parser;
use cli::{Cli, Command};

fn main() -> Result<()> {
    let cli = Cli::parse();
    let _config = config::load();
    let _ = (&_config.default_duration, &_config.theme, &_config.layout);
    let db_path = config::database_path(cli.db.as_deref())?;

    match cli.command {
        Some(Command::Stats { last, keys }) => stats::stats(&db_path, last, keys),
        Some(Command::History { since }) => stats::history(&db_path, &since),
        Some(Command::Export { format }) => stats::export(&db_path, &format),
        None => tui::run(cli.test_options(), db_path),
    }
}
