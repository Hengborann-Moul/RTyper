use std::time::Duration;

use anyhow::Result;
use ratatui::crossterm::event::{self, Event, KeyEvent, KeyEventKind};

pub enum AppEvent {
    Input(KeyEvent),
    Tick,
}

/// Windows reports `Release` alongside `Press` for every key — as does any
/// terminal with the kitty keyboard protocol enabled — and adds `Repeat` while a
/// key is held. Acting on all of them registers a single physical keypress two
/// or more times, so only the press edge counts.
pub fn is_press(key: &KeyEvent) -> bool {
    key.kind == KeyEventKind::Press
}

/// Polls rather than blocks so the keyboard highlight can decay and the timer
/// can advance while the typist is idle.
pub fn next() -> Result<AppEvent> {
    if event::poll(Duration::from_millis(50))?
        && let Event::Key(key) = event::read()?
        && is_press(&key)
    {
        return Ok(AppEvent::Input(key));
    }
    Ok(AppEvent::Tick)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::crossterm::event::{KeyCode, KeyModifiers};

    fn key(kind: KeyEventKind) -> KeyEvent {
        KeyEvent::new_with_kind(KeyCode::Char('a'), KeyModifiers::NONE, kind)
    }

    #[test]
    fn only_the_press_edge_is_accepted() {
        assert!(is_press(&key(KeyEventKind::Press)));
        assert!(!is_press(&key(KeyEventKind::Release)));
        assert!(!is_press(&key(KeyEventKind::Repeat)));
    }

    #[test]
    fn one_physical_keypress_yields_one_input_on_windows() {
        // What the Windows console actually delivers for a single tap.
        let delivered = [key(KeyEventKind::Press), key(KeyEventKind::Release)];
        assert_eq!(delivered.iter().filter(|event| is_press(event)).count(), 1);
    }
}
