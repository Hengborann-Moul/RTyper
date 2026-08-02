use std::{
    path::PathBuf,
    time::{Duration, Instant},
};

use anyhow::Result;
use chrono::Utc;
use ratatui::{
    Frame, Terminal,
    backend::Backend,
    crossterm::event::{KeyCode, KeyEvent, KeyModifiers},
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::Line,
    widgets::{Block, Borders, Paragraph},
};

use super::{
    event::{self, AppEvent},
    widgets::{
        branding, history,
        keyboard::{self, KeyboardState},
        metrics_bar, results, text_pane,
    },
};
use crate::{
    cli::TestOptions,
    corpus,
    engine::{Input, Metrics, TypingSession},
    storage::{SessionRecord, Storage},
};

enum Screen {
    Menu,
    Test,
    Results,
    History,
}
enum Mode {
    Timed(u64),
    Words(usize),
    File(PathBuf),
    Code(String),
    Zen,
}

struct TestState {
    mode: Mode,
    session: TypingSession,
    started_at: chrono::DateTime<Utc>,
    keyboard: KeyboardState,
    metrics: Metrics,
    corpus: String,
    language: Option<String>,
    saved: bool,
}

pub fn run<B: Backend>(
    terminal: &mut Terminal<B>,
    options: TestOptions,
    db_path: PathBuf,
) -> Result<()>
where
    B::Error: std::error::Error + Send + Sync + 'static,
{
    let storage = Storage::open(&db_path)?;
    let mut app = App::new(options, storage)?;
    loop {
        terminal.draw(|frame| app.draw(frame))?;
        match event::next()? {
            AppEvent::Input(key) => {
                if !app.input(key)? {
                    break;
                }
            }
            AppEvent::Tick => app.tick()?,
        }
    }
    Ok(())
}

struct App {
    screen: Screen,
    options: TestOptions,
    storage: Storage,
    test: Option<TestState>,
}

/// Splits the menu's inner area into the option list and, when the terminal can
/// spare the room, the signature column beside it.
///
/// The column is carved first and the fit judged on what it actually received:
/// the solver shrinks it whenever the menu's share leaves too little, so asking
/// [`branding::fits`] about the whole inner area instead would let the widest
/// word be clipped. When it does not fit, the list keeps the full width — the
/// layout the menu had before the signature existed.
///
/// Free-standing rather than a method so the width rule can be tested without a
/// terminal or a database.
fn menu_layout(inner: Rect) -> (Rect, Option<Rect>) {
    // The longest option line, plus a little air before the signature.
    const MENU_WIDTH: u16 = 22;
    // Air either side of the art, so it never sits flush against the border.
    const SIGNATURE_PAD: u16 = 2;

    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Min(MENU_WIDTH),
            Constraint::Length(branding::MIN_WIDTH + SIGNATURE_PAD),
        ])
        .split(inner);
    if branding::fits(chunks[1]) {
        (chunks[0], Some(chunks[1]))
    } else {
        (inner, None)
    }
}

impl App {
    fn new(options: TestOptions, storage: Storage) -> Result<Self> {
        let mut app = Self {
            screen: Screen::Menu,
            options,
            storage,
            test: None,
        };
        if app.has_explicit_mode() {
            app.start_mode(app.mode_from_options())?;
        }
        Ok(app)
    }

    fn has_explicit_mode(&self) -> bool {
        self.options.time.is_some()
            || self.options.words.is_some()
            || self.options.file.is_some()
            || self.options.code.is_some()
            || self.options.zen
    }

    fn mode_from_options(&self) -> Mode {
        if let Some(time) = self.options.time {
            Mode::Timed(time)
        } else if let Some(words) = self.options.words {
            Mode::Words(words)
        } else if let Some(file) = &self.options.file {
            Mode::File(file.clone())
        } else if let Some(code) = &self.options.code {
            Mode::Code(code.clone())
        } else {
            Mode::Zen
        }
    }

    fn start_mode(&mut self, mode: Mode) -> Result<()> {
        let mut rng = rand::rng();
        let (target, corpus_name, language) = match &mode {
            // Enough words that a long timed run cannot exhaust the text.
            Mode::Timed(_) => (corpus::words(&mut rng, 400), "english_1k".to_string(), None),
            Mode::Words(count) => (
                corpus::words(&mut rng, *count),
                "english_1k".to_string(),
                None,
            ),
            Mode::File(path) => (corpus::file(path)?, path.display().to_string(), None),
            Mode::Code(language) => {
                let (text, label) = corpus::code(&mut rng, language)?;
                (text, label, Some(language.clone()))
            }
            Mode::Zen => (corpus::zen(&mut rng), "zen".to_string(), None),
        };
        self.test = Some(TestState {
            mode,
            session: TypingSession::new(target),
            started_at: Utc::now(),
            keyboard: KeyboardState::default(),
            metrics: Metrics::from_parts(&[], &[], 0, 1),
            corpus: corpus_name,
            language,
            saved: false,
        });
        self.screen = Screen::Test;
        Ok(())
    }

    fn input(&mut self, key: KeyEvent) -> Result<bool> {
        if key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL) {
            return Ok(false);
        }
        // Shortcuts must never be typed into the test as literal characters.
        if key
            .modifiers
            .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT)
        {
            return Ok(true);
        }
        match self.screen {
            Screen::Menu => match key.code {
                KeyCode::Char('1') => self.start_mode(Mode::Timed(60))?,
                KeyCode::Char('2') => self.start_mode(Mode::Timed(180))?,
                KeyCode::Char('3') => self.start_mode(Mode::Words(50))?,
                KeyCode::Char('4') => self.start_mode(Mode::Code("rust".to_string()))?,
                KeyCode::Char('q') | KeyCode::Esc => return Ok(false),
                _ => {}
            },
            Screen::Test => {
                let Some(test) = self.test.as_mut() else {
                    return Ok(true);
                };
                let input = match key.code {
                    KeyCode::Char(character) => Some(Input::Char(character)),
                    // Code snippets contain newlines; without this the test
                    // cannot be advanced past the first line break.
                    KeyCode::Enter => Some(Input::Char('\n')),
                    KeyCode::Backspace => Some(Input::Backspace),
                    KeyCode::Esc => Some(Input::Escape),
                    _ => None,
                };
                if let Some(input) = input {
                    let actual = match input {
                        Input::Char(character) => Some(character),
                        // Backspace carries no character of its own, so the
                        // delete cap is addressed through a sentinel.
                        Input::Backspace => Some(keyboard::BACKSPACE),
                        Input::Escape => None,
                    };
                    let correct = test.session.handle(input, Instant::now());
                    if let Some(actual) = actual {
                        test.keyboard.press(actual, correct);
                    }
                    self.finish_if_needed()?;
                }
            }
            Screen::Results => match key.code {
                KeyCode::Tab => {
                    if let Some(test) = &self.test {
                        let target = test.session.target().iter().collect::<String>();
                        let mode = match &test.mode {
                            Mode::Timed(value) => Mode::Timed(*value),
                            Mode::Words(value) => Mode::Words(*value),
                            Mode::File(path) => Mode::File(path.clone()),
                            Mode::Code(value) => Mode::Code(value.clone()),
                            Mode::Zen => Mode::Zen,
                        };
                        let (corpus, language) = (test.corpus.clone(), test.language.clone());
                        self.test = Some(TestState {
                            mode,
                            session: TypingSession::new(target),
                            started_at: Utc::now(),
                            keyboard: KeyboardState::default(),
                            metrics: Metrics::from_parts(&[], &[], 0, 1),
                            corpus,
                            language,
                            saved: false,
                        });
                        self.screen = Screen::Test;
                    }
                }
                KeyCode::Enter => self.start_mode(
                    self.test
                        .as_ref()
                        .map(|test| match &test.mode {
                            Mode::Timed(v) => Mode::Timed(*v),
                            Mode::Words(v) => Mode::Words(*v),
                            Mode::File(p) => Mode::File(p.clone()),
                            Mode::Code(v) => Mode::Code(v.clone()),
                            Mode::Zen => Mode::Zen,
                        })
                        .unwrap_or(Mode::Timed(60)),
                )?,
                KeyCode::Char('h') => self.screen = Screen::History,
                KeyCode::Char('q') | KeyCode::Esc => return Ok(false),
                _ => {}
            },
            Screen::History => match key.code {
                KeyCode::Char('q') => return Ok(false),
                KeyCode::Esc | KeyCode::Char('h') => self.screen = Screen::Results,
                _ => {}
            },
        }
        Ok(true)
    }

    fn tick(&mut self) -> Result<()> {
        if let Some(test) = self.test.as_ref()
            && let Mode::Timed(seconds) = test.mode
            // The countdown only runs once the first key has been pressed.
            && test.session.has_started()
            && test.session.elapsed(Instant::now()) >= Duration::from_secs(seconds)
        {
            if let Some(test) = self.test.as_mut() {
                test.session.stop();
            }
            self.finish_if_needed()?;
        }
        Ok(())
    }

    fn finish_if_needed(&mut self) -> Result<()> {
        let Some(test) = self.test.as_mut() else {
            return Ok(());
        };
        if !test.session.is_finished() || test.saved {
            return Ok(());
        }
        let duration = test.session.elapsed(Instant::now()).as_millis() as u64;
        test.metrics = Metrics::from_session(&test.session, duration.max(1));
        // Abandoning a test before typing anything is not a result: recording it
        // would drag down the rolling average with an empty 0 WPM row.
        if !test.session.has_started() {
            test.saved = true;
            self.screen = Screen::Results;
            return Ok(());
        }
        let mode = match &test.mode {
            Mode::Timed(_) => "timed",
            Mode::Words(_) => "words",
            Mode::File(_) => "file",
            Mode::Code(_) => "code",
            Mode::Zen => "zen",
        };
        self.storage.insert_session(&SessionRecord {
            started_at: test.started_at,
            mode: mode.to_string(),
            corpus: test.corpus.clone(),
            language: test.language.clone(),
            metrics: test.metrics.clone(),
        })?;
        test.saved = true;
        self.screen = Screen::Results;
        Ok(())
    }

    fn draw(&mut self, frame: &mut Frame) {
        match self.screen {
            Screen::Menu => self.draw_menu(frame),
            Screen::Test => self.draw_test(frame),
            Screen::Results => {
                if let Some(test) = &self.test {
                    results::render(
                        frame,
                        frame.area(),
                        &test.metrics,
                        self.storage.rolling_average(10).ok().flatten(),
                    );
                }
            }
            Screen::History => {
                let sessions = self.storage.recent(100).unwrap_or_default();
                history::render(frame, frame.area(), &sessions);
            }
        }
    }

    fn draw_menu(&self, frame: &mut Frame) {
        let text = vec![
            Line::from("RTyper"),
            Line::from(""),
            Line::from("1  Timed 60 seconds"),
            Line::from("2  Timed 3 minutes"),
            Line::from("3  Words 50"),
            Line::from("4  Rust code snippet"),
            Line::from("q  Quit"),
        ];
        let block = Block::default()
            .borders(Borders::ALL)
            .title(" Developer typing trainer ");
        let inner = block.inner(frame.area());
        frame.render_widget(block, frame.area());

        let (menu_area, signature) = menu_layout(inner);
        if let Some(signature) = signature {
            branding::render(frame, signature);
        }
        frame.render_widget(
            Paragraph::new(text).style(Style::default().fg(Color::Cyan)),
            menu_area,
        );
    }

    fn draw_test(&self, frame: &mut Frame) {
        let Some(test) = &self.test else { return };
        // The text pane shows three rows plus its border and never uses more,
        // so every surplus row is the keyboard's to take.
        const TEXT_HEIGHT: u16 = 5;
        const BAR_HEIGHT: u16 = 3;
        // Slack around the board so it sits centred rather than wedged against
        // the pane above it.
        const KEYBOARD_MARGIN: u16 = 2;

        let area = frame.area();
        let budget = area.height.saturating_sub(TEXT_HEIGHT + BAR_HEIGHT);
        let keyboard_height = budget.min(keyboard::desired_height(area.width) + KEYBOARD_MARGIN);
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Min(TEXT_HEIGHT),
                Constraint::Length(keyboard_height),
                Constraint::Length(BAR_HEIGHT),
            ])
            .split(area);
        text_pane::render(frame, chunks[0], &test.session);
        test.keyboard
            .render(frame, chunks[1], test.session.next_char());
        // Per-frame, so skip the per-key aggregation the bar never shows.
        let live = Metrics::live(
            &test.session,
            test.session.elapsed(Instant::now()).as_millis() as u64 + 1,
        );
        metrics_bar::render(frame, chunks[2], &live);
        let title = match test.mode {
            Mode::Timed(seconds) => format!(" RTyper · {seconds}s · Esc finish "),
            Mode::Words(words) => format!(" RTyper · {words} words "),
            Mode::File(_) => " RTyper · file ".to_string(),
            Mode::Code(_) => " RTyper · code ".to_string(),
            Mode::Zen => " RTyper · zen · Esc finish ".to_string(),
        };
        frame.render_widget(
            Paragraph::new(title).style(Style::default().add_modifier(Modifier::BOLD)),
            frame.area(),
        );
    }
}

#[cfg(test)]
mod tests {
    use ratatui::{Terminal, backend::TestBackend};

    use super::*;

    #[test]
    fn the_signature_column_is_never_narrower_than_its_art() {
        // Regression: the fit used to be judged against the whole inner width
        // rather than the column the signature actually receives. At 70 columns
        // the menu's share left 46, and the last letter of NEIGHBORHOOD was
        // sliced in half.
        for width in 0..=200u16 {
            for height in [0u16, 1, 12, 13, 24, 60] {
                let inner = Rect::new(0, 0, width, height);
                let (menu, signature) = menu_layout(inner);
                let Some(signature) = signature else {
                    assert_eq!(menu, inner, "the fallback must keep the whole width");
                    continue;
                };
                assert!(
                    signature.width >= branding::MIN_WIDTH,
                    "art clipped at {width}x{height}"
                );
                assert!(
                    signature.height >= branding::MIN_HEIGHT,
                    "art clipped at {width}x{height}"
                );
                assert!(menu.width > 0, "menu squeezed out at {width}x{height}");
                // The two columns must not overlap, or the art would paint over
                // the options.
                assert!(
                    menu.x + menu.width <= signature.x,
                    "columns overlap at {width}x{height}"
                );
            }
        }
    }

    #[test]
    fn the_menu_renders_into_every_plausible_terminal_size() {
        for (width, height) in [(80, 24), (100, 30), (70, 24), (80, 12), (40, 10), (1, 1)] {
            let file = tempfile::NamedTempFile::new().unwrap();
            let storage = Storage::open(file.path()).unwrap();
            let app = App::new(
                TestOptions {
                    time: None,
                    words: None,
                    file: None,
                    code: None,
                    zen: false,
                },
                storage,
            )
            .unwrap();
            let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
            terminal.draw(|frame| app.draw_menu(frame)).unwrap();
        }
    }
}
