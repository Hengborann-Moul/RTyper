//! The signature block on the menu screen: `by` over three words in block art.
//!
//! The menu list is only twenty columns wide, so everything to its right is
//! dead space. This fills it. Like the keyboard, the widget owns its art, knows
//! the exact size that art needs, and the caller skips it outright when the
//! terminal cannot spare the room — see [`fits`].

use ratatui::{
    Frame,
    layout::{Alignment, Rect},
    style::{Color, Style},
    text::Line,
    widgets::Paragraph,
};

/// Rendered one per line, largest last. Uppercase only: the alphabet below
/// carries no lowercase forms.
const WORDS: [&str; 3] = ["FRIENDLY", "NEIGHBORHOOD", "DEVELOPER"];

const GLYPH_WIDTH: u16 = 3;
const GLYPH_HEIGHT: usize = 3;

/// Stood in for any letter the alphabet does not carry. Blank rather than a
/// placemarker so a missing glyph costs a hole, never the layout: every row
/// stays the width [`MIN_WIDTH`] promises.
const BLANK: [&str; GLYPH_HEIGHT] = ["   ", "   ", "   "];

/// Every letter the three words need — fourteen of them. Hand-drawn at three
/// columns square, which is what keeps "NEIGHBORHOOD" inside an eighty-column
/// terminal once the menu has taken its share.
const ALPHABET: [(char, [&str; GLYPH_HEIGHT]); 14] = [
    ('B', ["█▀▄", "█▀▄", "▀▀ "]),
    ('D', ["█▀▄", "█ █", "▀▀ "]),
    ('E', ["█▀▀", "█▀▀", "▀▀▀"]),
    ('F', ["█▀▀", "█▀▀", "▀  "]),
    ('G', ["█▀▀", "█▄█", "▀▀▀"]),
    ('H', ["█ █", "█▀█", "▀ ▀"]),
    ('I', ["▀█▀", " █ ", "▀▀▀"]),
    ('L', ["█  ", "█  ", "▀▀▀"]),
    ('N', ["█▄█", "█ █", "▀ ▀"]),
    ('O', ["█▀█", "█ █", "▀▀▀"]),
    ('P', ["█▀▄", "█▀ ", "▀  "]),
    ('R', ["█▀▄", "█▀▄", "▀ ▀"]),
    ('V', ["█ █", "█ █", " ▀ "]),
    ('Y', ["█ █", "▀█▀", " ▀ "]),
];

/// Columns a word occupies: every letter is [`GLYPH_WIDTH`] wide with one
/// column of air between neighbours.
///
/// `len` is the character count because the alphabet is ASCII uppercase, which
/// `every_letter_in_the_words_has_a_glyph` pins down.
const fn word_width(word: &str) -> u16 {
    let letters = word.len() as u16;
    letters * GLYPH_WIDTH + letters - 1
}

/// Width of the widest word, which is the width of the whole block.
pub const MIN_WIDTH: u16 = {
    let mut widest = 0;
    let mut index = 0;
    while index < WORDS.len() {
        let width = word_width(WORDS[index]);
        if width > widest {
            widest = width;
        }
        index += 1;
    }
    widest
};

/// `by`, a blank, then each word over three rows with a blank between them.
pub const MIN_HEIGHT: u16 = 2 + WORDS.len() as u16 * (GLYPH_HEIGHT as u16 + 1) - 1;

fn glyph(letter: char) -> [&'static str; GLYPH_HEIGHT] {
    let mut index = 0;
    while index < ALPHABET.len() {
        let (candidate, art) = ALPHABET[index];
        if candidate == letter {
            return art;
        }
        index += 1;
    }
    BLANK
}

/// One word as its three rows of art.
fn word_rows(word: &str) -> [String; GLYPH_HEIGHT] {
    let mut rows = [const { String::new() }; GLYPH_HEIGHT];
    for (index, letter) in word.chars().enumerate() {
        let art = glyph(letter);
        for (row, out) in rows.iter_mut().enumerate() {
            if index > 0 {
                out.push(' ');
            }
            out.push_str(art[row]);
        }
    }
    rows
}

/// The whole block, top to bottom. Exactly [`MIN_HEIGHT`] lines, none wider
/// than [`MIN_WIDTH`]; the caller centres them.
fn art() -> Vec<Line<'static>> {
    let mut lines = vec![Line::from("by"), Line::from("")];
    for (index, word) in WORDS.iter().enumerate() {
        if index > 0 {
            lines.push(Line::from(""));
        }
        lines.extend(word_rows(word).into_iter().map(Line::from));
    }
    lines
}

/// Whether `area` can hold the block. The menu falls back to its full-width
/// layout when this is false, so a narrow terminal loses the signature rather
/// than having it clipped.
pub fn fits(area: Rect) -> bool {
    area.width >= MIN_WIDTH && area.height >= MIN_HEIGHT
}

pub fn render(frame: &mut Frame, area: Rect) {
    frame.render_widget(
        Paragraph::new(art())
            // Grey, so the signature recedes and the cyan options keep the eye.
            .style(Style::default().fg(Color::DarkGray))
            .alignment(Alignment::Center),
        area,
    );
}

#[cfg(test)]
mod tests {
    use ratatui::{Terminal, backend::TestBackend};
    use unicode_width::UnicodeWidthStr;

    use super::*;

    #[test]
    fn every_glyph_is_exactly_three_by_three() {
        for (letter, art) in ALPHABET {
            assert_eq!(art.len(), GLYPH_HEIGHT, "{letter} has the wrong row count");
            for row in art {
                // Exact, not "at most": a short row shears everything to its
                // right out of column.
                assert_eq!(
                    row.width(),
                    usize::from(GLYPH_WIDTH),
                    "{letter} has a row of the wrong width"
                );
            }
        }
    }

    #[test]
    fn every_letter_in_the_words_has_a_glyph() {
        for word in WORDS {
            assert!(word.is_ascii(), "{word} is not ASCII, so word_width lies");
            for letter in word.chars() {
                assert!(
                    ALPHABET.iter().any(|(candidate, _)| *candidate == letter),
                    "{word} needs a glyph for {letter}"
                );
            }
        }
    }

    #[test]
    fn the_art_matches_the_size_it_advertises() {
        let lines = art();
        assert_eq!(lines.len(), usize::from(MIN_HEIGHT), "wrong height");
        for line in &lines {
            assert!(
                line.width() <= usize::from(MIN_WIDTH),
                "a line overruns the advertised width"
            );
        }
        // The widest word is the block's width, so something must reach it.
        assert!(
            lines
                .iter()
                .any(|line| line.width() == usize::from(MIN_WIDTH)),
            "nothing reaches the advertised width"
        );
    }

    #[test]
    fn the_signature_is_skipped_when_the_panel_is_too_small() {
        assert!(fits(Rect::new(0, 0, MIN_WIDTH, MIN_HEIGHT)));
        assert!(!fits(Rect::new(0, 0, MIN_WIDTH - 1, MIN_HEIGHT)));
        assert!(!fits(Rect::new(0, 0, MIN_WIDTH, MIN_HEIGHT - 1)));
        assert!(!fits(Rect::new(0, 0, 0, 0)));
    }

    #[test]
    fn centring_never_truncates_the_widest_word() {
        // The art is centred, so a panel one column short loses a letter
        // silently rather than failing. Rendered at its exact width, every row
        // must match what a roomier panel produces.
        let rendered = |width: u16| {
            let mut terminal = Terminal::new(TestBackend::new(width, MIN_HEIGHT)).unwrap();
            terminal.draw(|frame| render(frame, frame.area())).unwrap();
            let buffer = terminal.backend().buffer().clone();
            (0..MIN_HEIGHT)
                .map(|row| {
                    (0..width)
                        .map(|column| buffer[(column, row)].symbol())
                        .collect::<String>()
                        .trim()
                        .to_string()
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(rendered(MIN_WIDTH), rendered(MIN_WIDTH + 10));
    }

    #[test]
    fn renders_into_every_plausible_terminal_size() {
        for (width, height) in [
            (40, 10),
            (80, 24),
            (100, 30),
            (200, 60),
            (10, 3),
            (1, 1),
            (MIN_WIDTH, MIN_HEIGHT),
        ] {
            let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
            terminal.draw(|frame| render(frame, frame.area())).unwrap();
        }
    }
}
