//! The on-screen keyboard: a MacBook layout without the function key row.
//!
//! [`layout`] describes the board — which caps exist and where they fall. This
//! file holds the live state (what was struck, and when), decides how each cap
//! should be painted, and turns the whole thing into styled lines.

mod layout;

use std::{
    collections::HashMap,
    time::{Duration, Instant},
};

use ratatui::{
    Frame,
    layout::{Constraint, Rect},
    style::{Color, Style},
    text::{Line, Span},
    widgets::Paragraph,
};

pub use layout::{BACKSPACE, desired_height};
use layout::{
    FULL_HEIGHT, Key, ROWS, Role, Side, Tier, board_width, canonical, centred, gap, legend,
    requires_shift, shift_side, slot_edges, tier,
};

/// How long a key stays lit after it is struck. Terminals do not reliably
/// report key release, so the highlight decays on a timer instead.
const BLINK: Duration = Duration::from_millis(150);

/// Shown when the terminal cannot fit even the flat board. One line, which is
/// what `Tier::Hidden` reserves.
const HINT: &str = "keyboard hidden — enlarge terminal";

/// Corner and edge pieces of a key cap. Kept in one place so a terminal font
/// without the rounded forms can be served by swapping in `┌ ┐ └ ┘`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct CapArt {
    top_left: &'static str,
    top_right: &'static str,
    bottom_left: &'static str,
    bottom_right: &'static str,
    horizontal: &'static str,
    vertical: &'static str,
}

/// The resting cap: light and rounded, to read as a MacBook chiclet.
const ROUND: CapArt = CapArt {
    top_left: "╭",
    top_right: "╮",
    bottom_left: "╰",
    bottom_right: "╯",
    horizontal: "─",
    vertical: "│",
};

/// The highlighted cap. Weight is what carries the highlight — the keyboard
/// paints no backgrounds at all, so a lit key is marked by a heavier outline and
/// an accent-coloured legend rather than a fill.
const HEAVY: CapArt = CapArt {
    top_left: "┏",
    top_right: "┓",
    bottom_left: "┗",
    bottom_right: "┛",
    horizontal: "━",
    vertical: "┃",
};

/// How one cap is drawn: the weight of its border and the colour of both border
/// and legend.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct CapLook {
    art: CapArt,
    style: Style,
}

/// Untouched: light border and legend in the same muted grey.
const RESTING: CapLook = CapLook {
    art: ROUND,
    style: Style::new().fg(Color::Gray),
};

impl CapLook {
    const fn accented(colour: Color) -> Self {
        Self {
            art: HEAVY,
            style: Style::new().fg(colour),
        }
    }
}

#[derive(Default)]
pub struct KeyboardState {
    pressed: HashMap<char, (Instant, bool)>,
    shift: HashMap<Side, (Instant, bool)>,
}

impl KeyboardState {
    pub fn press(&mut self, key: char, correct: bool) {
        let now = Instant::now();
        let base = canonical(key);
        if requires_shift(key) {
            self.shift.insert(shift_side(base), (now, correct));
        }
        self.pressed.insert(base, (now, correct));
    }

    /// `Some(correct)` while the cap is still lit from a recent strike.
    fn hit(&self, key: &Key, now: Instant) -> Option<bool> {
        let &(at, correct) = match key.role {
            Role::Typing => key.chars.iter().find_map(|char| self.pressed.get(char))?,
            Role::Shift(side) => self.shift.get(&side)?,
            Role::Decorative => return None,
        };
        (now.saturating_duration_since(at) < BLINK).then_some(correct)
    }

    /// `expected` arrives already canonicalised.
    fn is_expected(key: &Key, expected: Option<char>, shift: Option<Side>) -> bool {
        match key.role {
            Role::Typing => expected.is_some_and(|char| key.chars.contains(&char)),
            Role::Shift(side) => shift == Some(side),
            Role::Decorative => false,
        }
    }

    /// How to draw one cap.
    ///
    /// Nothing here sets a background. A filled cap either swallowed its own
    /// border or, when the fill was held to the single enclosed row, read as a
    /// stripe across the middle rather than a key lighting up. Weight and colour
    /// carry the highlight instead.
    fn cap_look(
        &self,
        key: &Key,
        expected: Option<char>,
        shift: Option<Side>,
        now: Instant,
    ) -> CapLook {
        // A strike outranks the hint of what to type next.
        if let Some(correct) = self.hit(key, now) {
            return CapLook::accented(if correct { Color::Blue } else { Color::Red });
        }
        if Self::is_expected(key, expected, shift) {
            return CapLook::accented(Color::LightCyan);
        }
        RESTING
    }

    /// The keyboard as styled lines, exactly `width` columns wide and exactly
    /// `tier.height()` lines tall. Kept free of `Frame` so it can be measured
    /// in tests.
    fn art(
        &self,
        width: u16,
        tier: Tier,
        expected: Option<char>,
        now: Instant,
    ) -> Vec<Line<'static>> {
        let shift = expected
            .filter(|char| requires_shift(*char))
            .map(|char| shift_side(canonical(char)));
        let expected = expected.map(canonical);
        match tier {
            Tier::Full => self.boxed_art(width, expected, shift, now),
            Tier::Flat => self.flat_art(width, expected, shift, now),
            Tier::Hidden => vec![Line::from(Span::styled(
                centred(
                    &HINT.chars().take(usize::from(width)).collect::<String>(),
                    width,
                ),
                Style::default().fg(Color::DarkGray),
            ))],
        }
    }

    fn boxed_art(
        &self,
        width: u16,
        expected: Option<char>,
        shift: Option<Side>,
        now: Instant,
    ) -> Vec<Line<'static>> {
        let gap = gap(width);
        let mut lines = Vec::with_capacity(usize::from(FULL_HEIGHT));
        for row in ROWS {
            let edges = slot_edges(row, width);
            let (mut top, mut middle, mut bottom) = (Vec::new(), Vec::new(), Vec::new());
            for (index, key) in row.iter().enumerate() {
                let slot = edges[index + 1] - edges[index];
                // The last cap absorbs the gap it would otherwise trail, so the
                // row stays flush at both edges instead of ending in a blank.
                let last = index + 1 == row.len();
                let cap = if last { slot } else { slot - gap };
                let inner = cap.saturating_sub(2);
                // Border weight is per cap, so a highlighted key thickens while
                // its neighbours stay light.
                let CapLook { art, style } = self.cap_look(key, expected, shift, now);

                let bar = art.horizontal.repeat(usize::from(inner));
                top.push(Span::styled(
                    format!("{}{bar}{}", art.top_left, art.top_right),
                    style,
                ));
                bottom.push(Span::styled(
                    format!("{}{bar}{}", art.bottom_left, art.bottom_right),
                    style,
                ));
                middle.push(Span::styled(
                    format!(
                        "{}{}{}",
                        art.vertical,
                        centred(legend(key, inner), inner),
                        art.vertical
                    ),
                    style,
                ));

                if !last && gap > 0 {
                    let filler = Span::raw(" ".repeat(usize::from(gap)));
                    top.push(filler.clone());
                    middle.push(filler.clone());
                    bottom.push(filler);
                }
            }
            lines.push(Line::from(top));
            lines.push(Line::from(middle));
            lines.push(Line::from(bottom));
        }
        lines
    }

    fn flat_art(
        &self,
        width: u16,
        expected: Option<char>,
        shift: Option<Side>,
        now: Instant,
    ) -> Vec<Line<'static>> {
        ROWS.iter()
            .map(|row| {
                let edges = slot_edges(row, width);
                Line::from(
                    row.iter()
                        .enumerate()
                        .map(|(index, key)| {
                            let slot = edges[index + 1] - edges[index];
                            // Without borders to divide them, neighbouring
                            // legends run together into words ("tabQ"), so one
                            // column of every slot is held back as a separator.
                            let last = index + 1 == row.len();
                            let room = if last { slot } else { slot.saturating_sub(1) };
                            // Styling the whole slot, not just the legend, makes
                            // a strike read as a filled block at this size.
                            Span::styled(
                                format!(
                                    "{}{}",
                                    centred(legend(key, room), room),
                                    " ".repeat(usize::from(slot - room))
                                ),
                                // No borders at this size, so colour alone marks
                                // the key.
                                self.cap_look(key, expected, shift, now).style,
                            )
                        })
                        .collect::<Vec<_>>(),
                )
            })
            .collect()
    }

    pub fn render(&self, frame: &mut Frame, area: Rect, expected: Option<char>) {
        if area.width == 0 || area.height == 0 {
            return;
        }
        let tier = tier(area.width, area.height);
        // The hint is prose, not a board, so it takes the room it is given.
        let width = match tier {
            Tier::Hidden => area.width,
            Tier::Full | Tier::Flat => board_width(area.width),
        };
        let lines = self.art(width, tier, expected, Instant::now());
        let board = area.centered(Constraint::Length(width), Constraint::Length(tier.height()));
        frame.render_widget(Paragraph::new(lines), board);
    }
}

#[cfg(test)]
mod tests {
    use ratatui::{Terminal, backend::TestBackend};

    // Width bounds are only ever exercised here; the renderer itself takes its
    // width from the caller.
    use super::layout::{FLAT_MIN_WIDTH, FULL_MIN_WIDTH, PREFERRED_WIDTH, cap, shift_cap};
    use super::*;

    #[test]
    fn the_art_is_exactly_the_size_it_advertises() {
        let state = KeyboardState::default();
        let now = Instant::now();
        for width in FLAT_MIN_WIDTH..=PREFERRED_WIDTH {
            for tier in [Tier::Full, Tier::Flat, Tier::Hidden] {
                if tier == Tier::Full && width < FULL_MIN_WIDTH {
                    continue;
                }
                let lines = state.art(width, tier, Some('a'), now);
                assert_eq!(lines.len(), usize::from(tier.height()), "wrong height");
                for line in &lines {
                    // Exact, not "at most": an under-wide line is a rounding bug.
                    assert_eq!(line.width(), usize::from(width), "wrong width at {width}");
                }
            }
        }
    }

    #[test]
    fn the_shift_cap_does_not_light_when_s_is_typed() {
        // Regression: identity used to come from the label's first character,
        // so typing `s` lit the cap captioned "shift".
        let mut state = KeyboardState::default();
        state.press('s', true);
        let now = Instant::now();
        let base = RESTING;

        assert_eq!(state.cap_look(shift_cap(Side::Left), None, None, now), base);
        assert_eq!(
            state.cap_look(shift_cap(Side::Right), None, None, now),
            base
        );
        assert_ne!(
            state.cap_look(cap(&['s']), None, None, now),
            base,
            "the s cap itself should be lit"
        );
    }

    #[test]
    fn pressing_an_uppercase_letter_lights_the_opposite_shift() {
        let now = Instant::now();
        let base = RESTING;

        let mut left_hand = KeyboardState::default();
        left_hand.press('A', true);
        assert_ne!(
            left_hand.cap_look(shift_cap(Side::Right), None, None, now),
            base
        );
        assert_eq!(
            left_hand.cap_look(shift_cap(Side::Left), None, None, now),
            base
        );

        let mut right_hand = KeyboardState::default();
        right_hand.press('P', true);
        assert_ne!(
            right_hand.cap_look(shift_cap(Side::Left), None, None, now),
            base
        );
        assert_eq!(
            right_hand.cap_look(shift_cap(Side::Right), None, None, now),
            base
        );
    }

    #[test]
    fn an_expected_uppercase_highlights_the_shift_in_advance() {
        let state = KeyboardState::default();
        let now = Instant::now();
        let expected = Some('A');
        let shift = expected
            .filter(|char| requires_shift(*char))
            .map(|char| shift_side(canonical(char)));

        let lit = state.cap_look(shift_cap(Side::Right), Some('a'), shift, now);
        assert_eq!(
            lit,
            CapLook::accented(Color::LightCyan),
            "shift should be flagged early"
        );
        assert_eq!(
            state.cap_look(shift_cap(Side::Left), Some('a'), shift, now),
            RESTING,
            "the shift that is not needed stays unfilled"
        );
    }

    #[test]
    fn the_keyboard_never_paints_a_background() {
        // The highlight is carried by border weight and colour alone. A fill
        // either swallowed the cap's own border or read as a stripe across it.
        let mut state = KeyboardState::default();
        state.press('f', true);
        state.press('j', false);
        let now = Instant::now();

        for width in [FLAT_MIN_WIDTH, FULL_MIN_WIDTH, PREFERRED_WIDTH] {
            for tier in [Tier::Full, Tier::Flat, Tier::Hidden] {
                if tier == Tier::Full && width < FULL_MIN_WIDTH {
                    continue;
                }
                for line in state.art(width, tier, Some('R'), now) {
                    for span in &line.spans {
                        assert_eq!(span.style.bg, None, "a span carries a background");
                    }
                }
            }
        }
    }

    #[test]
    fn a_highlighted_cap_thickens_its_border() {
        let mut state = KeyboardState::default();
        state.press('f', true);
        let now = Instant::now();

        assert_eq!(state.cap_look(cap(&['r']), Some('r'), None, now).art, HEAVY);
        assert_eq!(state.cap_look(cap(&['f']), None, None, now).art, HEAVY);
        assert_eq!(state.cap_look(cap(&['e']), Some('r'), None, now).art, ROUND);
        assert_eq!(RESTING.art, ROUND);
    }

    #[test]
    fn blink_decays_after_the_window() {
        let mut state = KeyboardState::default();
        state.press('a', true);
        let now = Instant::now();
        let base = RESTING;
        let a = cap(&['a']);

        assert_ne!(state.cap_look(a, None, None, now), base, "should be lit");
        assert_eq!(
            state.cap_look(a, None, None, now + BLINK),
            base,
            "should have decayed"
        );
        assert_eq!(
            state.cap_look(cap(&['b']), None, None, now),
            base,
            "untouched key"
        );
    }

    #[test]
    fn the_board_is_centred_in_its_area() {
        let board = Rect::new(0, 0, 100, 20).centered(
            Constraint::Length(PREFERRED_WIDTH),
            Constraint::Length(FULL_HEIGHT),
        );
        assert_eq!(board.width, PREFERRED_WIDTH);
        assert_eq!(board.height, FULL_HEIGHT);
        // 10 spare columns split evenly; the 5 spare rows cannot be, and the
        // solver gives the extra one to the top.
        assert_eq!(board.x, 5);
        assert_eq!(board.y, 3);
    }

    #[test]
    fn renders_into_every_plausible_terminal_size() {
        let mut state = KeyboardState::default();
        state.press('A', true);
        state.press(' ', false);
        for (width, height) in [
            (40, 10),
            (80, 24),
            (100, 30),
            (200, 60),
            (10, 3),
            (1, 1),
            (60, 15),
        ] {
            let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
            terminal
                .draw(|frame| state.render(frame, frame.area(), Some('Q')))
                .unwrap();
        }
    }
}
