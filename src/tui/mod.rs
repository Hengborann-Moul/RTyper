mod app;
mod event;
mod widgets;

use std::io;
use std::path::PathBuf;

use anyhow::Result;
use ratatui::{
    Terminal,
    backend::CrosstermBackend,
    crossterm::{
        execute,
        terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
    },
};

use crate::cli::TestOptions;

pub fn run(options: TestOptions, db_path: PathBuf) -> Result<()> {
    // Validate what we can while stdout is still a normal terminal, so a bad
    // argument prints an error instead of flickering the alternate screen.
    if let Some(language) = options.code.as_deref() {
        crate::corpus::ensure_code_language(language)?;
    }
    if let Some(path) = options.file.as_deref() {
        crate::corpus::ensure_file_readable(path)?;
    }
    let mut terminal = setup_terminal()?;
    let result = app::run(&mut terminal, options, db_path);
    restore_terminal(&mut terminal)?;
    result
}

fn setup_terminal() -> Result<Terminal<CrosstermBackend<io::Stdout>>> {
    let stdout = io::stdout();
    enable_raw_mode()?;
    execute!(io::stdout(), EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let terminal = Terminal::new(backend)?;
    std::panic::set_hook(Box::new(|panic_info| {
        let _ = disable_raw_mode();
        let _ = execute!(io::stdout(), LeaveAlternateScreen);
        eprintln!("{panic_info}");
    }));
    Ok(terminal)
}

fn restore_terminal(terminal: &mut Terminal<CrosstermBackend<io::Stdout>>) -> Result<()> {
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;
    Ok(())
}
