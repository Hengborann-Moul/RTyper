use std::ops::Range;

use ratatui::{
    Frame,
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
};

use crate::engine::{CharState, TypingSession};

/// Rows visible in the pane at once.
const VISIBLE_ROWS: usize = 3;

/// Greedy word wrap into rows of character indices.
///
/// The rendered row — not the logical line — is the unit the viewport scrolls
/// by, so rows are measured here rather than delegated to `Wrap`. Explicit
/// newlines end a row and are themselves excluded from every range, since they
/// occupy no column.
pub fn wrap_rows(target: &[char], width: usize) -> Vec<Range<usize>> {
    let width = width.max(1);
    let mut rows = Vec::new();
    let mut start = 0usize;
    let mut index = 0usize;
    // Index just past the most recent space, i.e. where the next row would begin
    // if we broke on a word boundary.
    let mut last_break: Option<usize> = None;

    while index < target.len() {
        if target[index] == '\n' {
            rows.push(start..index);
            index += 1;
            start = index;
            last_break = None;
            continue;
        }
        if index - start == width {
            // Break on the last word boundary; fall back to a hard break for a
            // word longer than the pane.
            let cut = match last_break {
                Some(boundary) if boundary > start => boundary,
                _ => index,
            };
            rows.push(start..cut);
            start = cut;
            last_break = None;
            continue;
        }
        if target[index] == ' ' {
            last_break = Some(index + 1);
        }
        index += 1;
    }
    rows.push(start..target.len());
    rows
}

fn cursor_row(rows: &[Range<usize>], cursor: usize) -> usize {
    rows.iter()
        .position(|row| cursor < row.end)
        .unwrap_or_else(|| rows.len().saturating_sub(1))
}

pub fn render(frame: &mut Frame, area: Rect, session: &TypingSession) {
    let block = Block::default().title(" Text ").borders(Borders::ALL);
    let inner = block.inner(area);
    if inner.width == 0 || inner.height == 0 {
        frame.render_widget(block, area);
        return;
    }

    let target = session.target();
    let cursor = session.cursor();
    let rows = wrap_rows(target, inner.width as usize);
    let current = cursor_row(&rows, cursor);

    // Keep one row of context above the cursor where there is one.
    let first = current.saturating_sub(1);
    let mut lines: Vec<Line> = rows
        .iter()
        .skip(first)
        .take(VISIBLE_ROWS)
        .map(|row| {
            let spans = row
                .clone()
                .map(|index| {
                    let mut style = match session.states()[index] {
                        CharState::Correct => Style::default().fg(Color::Green),
                        CharState::Fixed => Style::default().fg(Color::Yellow),
                        CharState::Wrong => Style::default().fg(Color::Red),
                        CharState::Pending => Style::default().fg(Color::Gray),
                        CharState::Skipped => Style::default()
                            .fg(Color::DarkGray)
                            .add_modifier(Modifier::DIM),
                    };
                    if index == cursor {
                        style = style.bg(Color::Blue).fg(Color::White);
                    }
                    Span::styled(target[index].to_string(), style)
                })
                .collect::<Vec<_>>();
            Line::from(spans)
        })
        .collect();
    while lines.len() < VISIBLE_ROWS {
        lines.push(Line::from(""));
    }

    frame.render_widget(Paragraph::new(lines).block(block), area);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chars(text: &str) -> Vec<char> {
        text.chars().collect()
    }

    #[test]
    fn wraps_on_word_boundaries() {
        let target = chars("aa bb cc");
        assert_eq!(wrap_rows(&target, 5), vec![0..3, 3..8]);
    }

    #[test]
    fn breaks_at_the_last_boundary_before_the_limit() {
        let target = chars("aa b c d");
        // Width 5 fits "aa b " exactly; the break is taken after the later space.
        assert_eq!(wrap_rows(&target, 5), vec![0..5, 5..8]);
    }

    #[test]
    fn hard_breaks_a_word_longer_than_the_pane() {
        let target = chars("abcdefgh");
        assert_eq!(wrap_rows(&target, 3), vec![0..3, 3..6, 6..8]);
    }

    #[test]
    fn newlines_end_a_row_and_are_not_rendered() {
        let target = chars("ab\ncd");
        let rows = wrap_rows(&target, 10);
        assert_eq!(rows, vec![0..2, 3..5]);
        // Index 2 is the newline and appears in no row.
        assert!(!rows.iter().any(|row| row.contains(&2)));
    }

    #[test]
    fn a_row_ending_exactly_at_the_width_does_not_spill() {
        let target = chars("abcde fg");
        let rows = wrap_rows(&target, 5);
        assert_eq!(rows, vec![0..5, 5..8]);
        assert!(rows.iter().all(|row| row.len() <= 5));
    }

    #[test]
    fn viewport_follows_the_cursor_through_a_long_single_line() {
        // The word-mode case: one long line with no newlines at all.
        let target = chars(&"word ".repeat(40));
        let rows = wrap_rows(&target, 20);
        assert!(rows.len() > VISIBLE_ROWS, "expected the text to wrap");

        // Early on the viewport sits at the top...
        assert_eq!(cursor_row(&rows, 0), 0);
        // ...and later it tracks the cursor instead of pinning to row 0.
        let late = target.len() - 1;
        let late_row = cursor_row(&rows, late);
        assert_eq!(late_row, rows.len() - 1);
        assert!(late_row >= VISIBLE_ROWS);
    }

    #[test]
    fn every_character_lands_in_exactly_one_row() {
        let target = chars("the quick brown fox\njumps over the lazy dog");
        let rows = wrap_rows(&target, 7);
        let covered: usize = rows.iter().map(|row| row.len()).sum();
        let newlines = target
            .iter()
            .filter(|character| **character == '\n')
            .count();
        assert_eq!(covered + newlines, target.len());
    }
}
