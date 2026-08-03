use std::path::PathBuf;

use clap::{Args, Parser, Subcommand};

#[derive(Debug, Parser)]
#[command(
    name = "rtyper",
    version,
    about = "A terminal typing trainer for developers",
    long_about = "A terminal typing trainer for developers.\n\n\
                  Run without arguments to open the menu, or pass exactly one mode flag to start \
                  a test immediately. Completed sessions are saved to a local SQLite database.",
    after_help = "During a test: Esc finishes the run, Tab restarts it, Ctrl-C exits.\n\
                  Run `rtyper help <COMMAND>` for details on a subcommand."
)]
pub struct Cli {
    #[command(flatten)]
    pub test: TestOptions,
    #[command(subcommand)]
    pub command: Option<Command>,
    /// SQLite file to read and write (defaults to the RTyper application-data directory)
    #[arg(
        long,
        global = true,
        env = "RTYPER_DB",
        value_name = "PATH",
        help_heading = "Database"
    )]
    pub db: Option<PathBuf>,
}

/// Test modes. These are mutually exclusive; pass at most one.
#[derive(Debug, Clone, Args)]
#[command(next_help_heading = "Test modes")]
pub struct TestOptions {
    /// Type for a fixed number of seconds
    #[arg(long, value_name = "SECONDS", conflicts_with_all = ["words", "file", "code", "zen"])]
    pub time: Option<u64>,
    /// Type a fixed number of words, then stop
    #[arg(long, value_name = "COUNT", conflicts_with_all = ["time", "file", "code", "zen"])]
    pub words: Option<usize>,
    /// Drill the contents of a text file
    #[arg(long, value_name = "PATH", conflicts_with_all = ["time", "words", "code", "zen"])]
    pub file: Option<PathBuf>,
    /// Drill a code snippet in the given language (rust, python, javascript, go, sql)
    #[arg(long, value_name = "LANG", conflicts_with_all = ["time", "words", "file", "zen"])]
    pub code: Option<String>,
    /// Type freely with no target text and no time limit
    #[arg(long, conflicts_with_all = ["time", "words", "file", "code"])]
    pub zen: bool,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Summarise recorded sessions
    Stats {
        /// Report on only the most recent N sessions
        #[arg(long, value_name = "N")]
        last: Option<usize>,
        /// Break the report down per key instead of per session
        #[arg(long)]
        keys: bool,
    },
    /// Show session history over a time window
    History {
        /// How far back to look, for example 7d, 30d, or 12h
        #[arg(long, default_value = "30d", value_name = "DURATION")]
        since: String,
    },
    /// Print all recorded sessions to stdout
    Export {
        /// Output format
        #[arg(long, default_value = "json", value_parser = ["csv", "json"], value_name = "FORMAT")]
        format: String,
    },
}

impl Cli {
    pub fn test_options(&self) -> TestOptions {
        self.test.clone()
    }
}
