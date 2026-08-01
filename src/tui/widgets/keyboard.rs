use std::{
    collections::HashMap,
    time::{Duration, Instant},
};

use ratatui::{
    Frame,
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
};

/// How long a key stays lit after it is struck. Terminals do not reliably
/// report key release, so the highlight decays on a timer instead.
const BLINK: Duration = Duration::from_millis(150);

/// Minimum inner width before the keyboard is worth drawing at all.
const MIN_WIDTH: u16 = 50;

/// Rows of key *labels*. Kept as explicit lists rather than a pre-spaced string
/// so that layout whitespace is never mistaken for a key: iterating the
/// characters of `"  q w e ..."` made the separators light up whenever the space
/// bar was struck.
const ROWS: &[&[&str]] = &[
    &[
        "`", "1", "2", "3", "4", "5", "6", "7", "8", "9", "0", "-", "=",
    ],
    &[
        "q", "w", "e", "r", "t", "y", "u", "i", "o", "p", "[", "]", "\\",
    ],
    &["a", "s", "d", "f", "g", "h", "j", "k", "l", ";", "'"],
    &["z", "x", "c", "v", "b", "n", "m", ",", ".", "/"],
];

/// Leading pad per row, for the usual staggered keyboard look.
const ROW_INDENT: &[usize] = &[0, 1, 2, 3];

const SPACE_BAR: &str = "─────── space ───────";

#[derive(Default)]
pub struct KeyboardState {
    pressed: HashMap<char, (Instant, bool)>,
}

impl KeyboardState {
    pub fn press(&mut self, key: char, correct: bool) {
        self.pressed
            .insert(key.to_ascii_lowercase(), (Instant::now(), correct));
    }

    fn blink_style(&self, key: char, now: Instant, base: Style) -> Style {
        match self.pressed.get(&key) {
            Some((at, correct)) if now.saturating_duration_since(*at) < BLINK => {
                if *correct {
                    base.bg(Color::Blue).fg(Color::White)
                } else {
                    base.bg(Color::Red).fg(Color::White)
                }
            }
            _ => base,
        }
    }

    pub fn render(&self, frame: &mut Frame, area: Rect, expected: Option<char>) {
        let block = Block::default().title(" Keyboard ").borders(Borders::ALL);
        if block.inner(area).width < MIN_WIDTH {
            frame.render_widget(
                Paragraph::new("Keyboard hidden: enlarge terminal").block(block),
                area,
            );
            return;
        }
        let now = Instant::now();
        let expected = expected.map(|value| value.to_ascii_lowercase());

        let mut lines: Vec<Line> = ROWS
            .iter()
            .enumerate()
            .map(|(row_index, keys)| {
                let mut spans = vec![Span::raw(" ".repeat(ROW_INDENT[row_index] * 2))];
                spans.extend(keys.iter().map(|label| {
                    let key = label.chars().next().unwrap_or(' ');
                    let mut style = Style::default().fg(Color::Gray);
                    if expected == Some(key) {
                        style = style.fg(Color::Cyan).add_modifier(Modifier::UNDERLINED);
                    }
                    style = self.blink_style(key, now, style);
                    Span::styled(format!("{label} "), style)
                }));
                Line::from(spans)
            })
            .collect();

        // The space bar is one wide key, not the letters of the word "space".
        let mut space_style = Style::default().fg(Color::Gray);
        if expected == Some(' ') {
            space_style = space_style
                .fg(Color::Cyan)
                .add_modifier(Modifier::UNDERLINED);
        }
        space_style = self.blink_style(' ', now, space_style);
        lines.push(Line::from(vec![
            Span::raw("      "),
            Span::styled(SPACE_BAR, space_style),
        ]));

        frame.render_widget(Paragraph::new(lines).block(block), area);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_whitespace_is_never_treated_as_a_key() {
        // Every entry is a real key label; none of them is blank.
        assert!(
            ROWS.iter()
                .flat_map(|row| row.iter())
                .all(|label| !label.trim().is_empty())
        );
        assert_eq!(ROWS.len(), ROW_INDENT.len());
    }

    #[test]
    fn the_space_bar_is_not_spelled_out_as_letter_keys() {
        // Regression: "space" as a row made s/p/a/c/e light a phantom key.
        let letters: Vec<char> = ROWS
            .iter()
            .flat_map(|row| row.iter())
            .filter_map(|label| label.chars().next())
            .collect();
        for key in ['s', 'p', 'a', 'c', 'e'] {
            assert_eq!(
                letters.iter().filter(|found| **found == key).count(),
                1,
                "key {key} should appear exactly once on the keyboard"
            );
        }
    }

    #[test]
    fn blink_decays_after_the_window() {
        let mut state = KeyboardState::default();
        state.press('a', true);
        let base = Style::default();
        let now = Instant::now();
        assert_ne!(state.blink_style('a', now, base), base, "should be lit");
        assert_eq!(
            state.blink_style('a', now + BLINK, base),
            base,
            "should have decayed"
        );
        assert_eq!(state.blink_style('b', now, base), base, "untouched key");
    }
}
