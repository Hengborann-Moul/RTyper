use std::path::PathBuf;

use clap::{Args, Parser, Subcommand};

#[derive(Debug, Parser)]
#[command(
    name = "rtyper",
    version,
    about = "A terminal typing trainer for developers"
)]
pub struct Cli {
    #[command(flatten)]
    pub test: TestOptions,
    #[command(subcommand)]
    pub command: Option<Command>,
    #[arg(long, global = true, env = "RTYPER_DB")]
    pub db: Option<PathBuf>,
}

#[derive(Debug, Clone, Args)]
pub struct TestOptions {
    #[arg(long, conflicts_with_all = ["words", "file", "code", "zen"])]
    pub time: Option<u64>,
    #[arg(long, conflicts_with_all = ["time", "file", "code", "zen"])]
    pub words: Option<usize>,
    #[arg(long, conflicts_with_all = ["time", "words", "code", "zen"])]
    pub file: Option<PathBuf>,
    #[arg(long, value_name = "LANG", conflicts_with_all = ["time", "words", "file", "zen"])]
    pub code: Option<String>,
    #[arg(long, conflicts_with_all = ["time", "words", "file", "code"])]
    pub zen: bool,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    Stats {
        #[arg(long)]
        last: Option<usize>,
        #[arg(long)]
        keys: bool,
    },
    History {
        #[arg(long, default_value = "30d")]
        since: String,
    },
    Export {
        #[arg(long, default_value = "json", value_parser = ["csv", "json"])]
        format: String,
    },
}

impl Cli {
    pub fn test_options(&self) -> TestOptions {
        self.test.clone()
    }
}
