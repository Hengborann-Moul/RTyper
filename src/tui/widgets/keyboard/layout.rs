//! Key tables and board geometry.
//!
//! Everything here is static description — which caps exist, how wide they are,
//! which characters each one owns — plus the arithmetic that turns that
//! description into column positions. Nothing in this file knows about styling,
//! drawing, or what the user has typed.

use unicode_width::UnicodeWidthStr;

/// Backspace. `KeyCode::Backspace` carries no character of its own, so the
/// delete cap is addressed through this sentinel rather than a printable char.
pub const BACKSPACE: char = '\u{8}';

/// Key widths in quarter units: a plain letter key is 1u, written here as 4.
/// Quarters are used because every width on a US keyboard (0.75u, 1.5u, 1.75u,
/// 2.25u, 2.75u) is a whole number of them, so the row arithmetic stays exact.
type Units = u16;

const U075: Units = 3;
const U1: Units = 4;
const U15: Units = 6;
const U175: Units = 7;
const U2: Units = 8;
const U225: Units = 9;
const U275: Units = 11;
const U5: Units = 20;

/// Every row is exactly 15u wide. This is what keeps the five rows flush at
/// both edges without any per-row indent fudging.
const ROW_UNITS: Units = 60;

/// Which shift a key is struck with. A left-hand key is shifted with the right
/// shift and vice versa, which is what the highlight teaches.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(super) enum Side {
    Left,
    Right,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Role {
    /// A cap that types the characters in `Key::chars`.
    Typing,
    /// Lights when the expected or struck character needs this shift.
    Shift(Side),
    /// Never lights: fn, control, option, command, arrows.
    Decorative,
}

pub(super) struct Key {
    /// Cap width in quarter units.
    width: Units,
    /// Legend printed when the cap is wide enough to hold it.
    pub(super) caption: &'static str,
    /// Narrow fallback legend, used when `caption` does not fit.
    glyph: &'static str,
    /// Characters this cap owns. Deliberately *not* derived from `caption`:
    /// reading the label's first character is what used to make the `shift`
    /// cap light up whenever `s` was typed.
    pub(super) chars: &'static [char],
    pub(super) role: Role,
}

const fn typing(caption: &'static str, chars: &'static [char]) -> Key {
    Key {
        width: U1,
        caption,
        glyph: caption,
        chars,
        role: Role::Typing,
    }
}

const fn wide(
    width: Units,
    caption: &'static str,
    glyph: &'static str,
    chars: &'static [char],
    role: Role,
) -> Key {
    Key {
        width,
        caption,
        glyph,
        chars,
        role,
    }
}

/// 13 × 1u + delete 2u = 60.
const ROW_DIGITS: &[Key] = &[
    typing("`", &['`']),
    typing("1", &['1']),
    typing("2", &['2']),
    typing("3", &['3']),
    typing("4", &['4']),
    typing("5", &['5']),
    typing("6", &['6']),
    typing("7", &['7']),
    typing("8", &['8']),
    typing("9", &['9']),
    typing("0", &['0']),
    typing("-", &['-']),
    typing("=", &['=']),
    wide(U2, "delete", "⌫", &[BACKSPACE], Role::Typing),
];

/// tab 1.5u + 12 × 1u + backslash 1.5u = 60.
const ROW_QWERTY: &[Key] = &[
    wide(U15, "tab", "⇥", &['\t'], Role::Typing),
    typing("Q", &['q']),
    typing("W", &['w']),
    typing("E", &['e']),
    typing("R", &['r']),
    typing("T", &['t']),
    typing("Y", &['y']),
    typing("U", &['u']),
    typing("I", &['i']),
    typing("O", &['o']),
    typing("P", &['p']),
    typing("[", &['[']),
    typing("]", &[']']),
    wide(U15, "\\", "\\", &['\\'], Role::Typing),
];

/// caps 1.75u + 11 × 1u + return 2.25u = 60.
const ROW_HOME: &[Key] = &[
    wide(U175, "caps", "⇪", &[], Role::Decorative),
    typing("A", &['a']),
    typing("S", &['s']),
    typing("D", &['d']),
    typing("F", &['f']),
    typing("G", &['g']),
    typing("H", &['h']),
    typing("J", &['j']),
    typing("K", &['k']),
    typing("L", &['l']),
    typing(";", &[';']),
    typing("'", &['\'']),
    wide(U225, "return", "↩", &['\n'], Role::Typing),
];

/// shift 2.25u + 10 × 1u + shift 2.75u = 60.
const ROW_ZXCV: &[Key] = &[
    wide(U225, "shift", "⇧", &[], Role::Shift(Side::Left)),
    typing("Z", &['z']),
    typing("X", &['x']),
    typing("C", &['c']),
    typing("V", &['v']),
    typing("B", &['b']),
    typing("N", &['n']),
    typing("M", &['m']),
    typing(",", &[',']),
    typing(".", &['.']),
    typing("/", &['/']),
    wide(U275, "shift", "⇧", &[], Role::Shift(Side::Right)),
];

/// 3 × 1u + 1.5u + space 5u + 1.5u + 1u + 4 × 0.75u = 60.
///
/// This row deliberately departs from the real hardware. A MacBook has 1.25u
/// command keys and a 3u arrow cluster whose up and down keys are half height
/// and stacked in a single column. A terminal cell cannot be split vertically,
/// so the cluster is flattened into four 0.75u caps — still 3u in total — and
/// the command keys take the leftover 0.5u. The row still measures exactly 15u,
/// so it stays flush with the four rows above it.
const ROW_BOTTOM: &[Key] = &[
    wide(U1, "fn", "fn", &[], Role::Decorative),
    wide(U1, "control", "⌃", &[], Role::Decorative),
    wide(U1, "option", "⌥", &[], Role::Decorative),
    wide(U15, "command", "⌘", &[], Role::Decorative),
    wide(U5, "space", "␣", &[' '], Role::Typing),
    wide(U15, "command", "⌘", &[], Role::Decorative),
    wide(U1, "option", "⌥", &[], Role::Decorative),
    wide(U075, "◀", "◀", &[], Role::Decorative),
    wide(U075, "▲", "▲", &[], Role::Decorative),
    wide(U075, "▼", "▼", &[], Role::Decorative),
    wide(U075, "▶", "▶", &[], Role::Decorative),
];

pub(super) const ROWS: &[&[Key]] = &[ROW_DIGITS, ROW_QWERTY, ROW_HOME, ROW_ZXCV, ROW_BOTTOM];

/// The two legends printed on every dual-legend US key.
const SHIFTED: &[(char, char)] = &[
    ('`', '~'),
    ('1', '!'),
    ('2', '@'),
    ('3', '#'),
    ('4', '$'),
    ('5', '%'),
    ('6', '^'),
    ('7', '&'),
    ('8', '*'),
    ('9', '('),
    ('0', ')'),
    ('-', '_'),
    ('=', '+'),
    ('[', '{'),
    (']', '}'),
    ('\\', '|'),
    (';', ':'),
    ('\'', '"'),
    (',', '<'),
    ('.', '>'),
    ('/', '?'),
];

/// Keys struck with the left hand, listed rather than derived from where the
/// cap sits: the stagger puts `h` geometrically left of centre even though it
/// belongs to the right hand.
const LEFT_HAND: &str = "`1234567qwertasdfgzxcvb";

/// The cap a character is filed under. `A` and `!` live on the `a` and `1`
/// caps rather than on caps of their own.
pub(super) fn canonical(key: char) -> char {
    if key.is_ascii_uppercase() {
        return key.to_ascii_lowercase();
    }
    SHIFTED
        .iter()
        .find(|(_, shifted)| *shifted == key)
        .map_or(key, |(base, _)| *base)
}

pub(super) fn requires_shift(key: char) -> bool {
    key.is_ascii_uppercase() || SHIFTED.iter().any(|(_, shifted)| *shifted == key)
}

pub(super) fn shift_side(base: char) -> Side {
    if LEFT_HAND.contains(base) {
        Side::Right
    } else {
        Side::Left
    }
}

/// Widest the board is allowed to grow. At 90 columns the 15u × 5-row keyboard
/// is 90 cells across and 15 down, which with the usual 2:1 terminal cell is
/// close to the 3:1 aspect of the real thing.
pub(super) const PREFERRED_WIDTH: u16 = 90;
/// Below this a 0.75u arrow cap can no longer hold two borders and an inner
/// column, so the boxed tier stops being drawable.
pub(super) const FULL_MIN_WIDTH: u16 = 60;
pub(super) const FLAT_MIN_WIDTH: u16 = 30;

pub(super) const FULL_HEIGHT: u16 = 15;
const FLAT_HEIGHT: u16 = 5;
/// One line, because the fallback is a single sentence of prose.
const HINT_HEIGHT: u16 = 1;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Tier {
    /// Boxed chiclet caps, three rows per keyboard row.
    Full,
    /// One row per keyboard row, legends only.
    Flat,
    /// A single line of apology.
    Hidden,
}

impl Tier {
    pub(super) const fn height(self) -> u16 {
        match self {
            Self::Full => FULL_HEIGHT,
            Self::Flat => FLAT_HEIGHT,
            Self::Hidden => HINT_HEIGHT,
        }
    }
}

pub(super) fn tier(width: u16, height: u16) -> Tier {
    if width >= FULL_MIN_WIDTH && height >= FULL_HEIGHT {
        Tier::Full
    } else if width >= FLAT_MIN_WIDTH && height >= FLAT_HEIGHT {
        Tier::Flat
    } else {
        Tier::Hidden
    }
}

/// Height the keyboard would like, given only a width.
///
/// The caller has to size the keyboard's chunk before it can hand over a `Rect`,
/// so this deliberately cannot consider height. `render` re-derives the tier
/// from the area it actually receives and degrades again if the caller could not
/// spare the rows, which makes a wrong guess here harmless.
pub fn desired_height(width: u16) -> u16 {
    if width >= FULL_MIN_WIDTH {
        FULL_HEIGHT
    } else if width >= FLAT_MIN_WIDTH {
        FLAT_HEIGHT
    } else {
        HINT_HEIGHT
    }
}

/// Column boundaries of every cap in a row.
///
/// Each edge is rounded from the running unit total rather than each width
/// being rounded on its own, so error never accumulates: the last edge lands on
/// `width` exactly and the five rows can never drift out of alignment.
pub(super) fn slot_edges(row: &[Key], width: u16) -> Vec<u16> {
    let total = u32::from(width);
    let per_row = u32::from(ROW_UNITS);
    let mut edges = Vec::with_capacity(row.len() + 1);
    edges.push(0);
    let mut units: u32 = 0;
    for key in row {
        units += u32::from(key.width);
        edges.push(((units * total + per_row / 2) / per_row) as u16);
    }
    edges
}

/// Widest board that divides evenly into whole columns per key.
///
/// A row is 15u, so a 1u cap is only a whole number of columns when the width
/// is a multiple of 15. At any other width the letter keys alternate between
/// two sizes and the board looks ragged, which is far more noticeable than the
/// few columns given up by rounding down. Both tier minimums are multiples of
/// 15, so the result never drops below the tier the caller already chose.
pub(super) fn board_width(available: u16) -> u16 {
    available.min(PREFERRED_WIDTH) / 15 * 15
}

/// A blank column between caps, so they read as discrete chiclets rather than a
/// grid. Only affordable once the narrowest cap can still spare it, which
/// happens from 80 columns up; below that the neighbouring `││` borders do the
/// separating on their own.
pub(super) fn gap(width: u16) -> u16 {
    u16::from(u32::from(width) * u32::from(U075) / u32::from(ROW_UNITS) >= 4)
}

/// The widest legend that fits, or nothing at all. Never returns something
/// wider than `room`, so a row can never overrun the width it was given.
pub(super) fn legend(key: &Key, room: u16) -> &'static str {
    let room = usize::from(room);
    if key.caption.width() <= room {
        key.caption
    } else if key.glyph.width() <= room {
        key.glyph
    } else {
        ""
    }
}

/// Centre `text` in `room` columns, surplus padding going right.
pub(super) fn centred(text: &str, room: u16) -> String {
    let pad = usize::from(room).saturating_sub(text.width());
    let left = pad / 2;
    format!("{}{}{}", " ".repeat(left), text, " ".repeat(pad - left))
}

/// Lookups over the key tables, shared with the parent module's tests.
#[cfg(test)]
pub(super) fn keys() -> impl Iterator<Item = &'static Key> {
    ROWS.iter().flat_map(|row| row.iter())
}

#[cfg(test)]
pub(super) fn cap(chars: &[char]) -> &'static Key {
    keys()
        .find(|key| key.chars == chars)
        .expect("no cap owns those characters")
}

#[cfg(test)]
pub(super) fn shift_cap(side: Side) -> &'static Key {
    keys()
        .find(|key| key.role == Role::Shift(side))
        .expect("no shift cap on that side")
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn every_row_is_fifteen_units() {
        // The single invariant that keeps the board rectangular.
        for row in ROWS {
            assert_eq!(
                row.iter().map(|key| key.width).sum::<Units>(),
                ROW_UNITS,
                "row does not measure 15u"
            );
        }
    }

    #[test]
    fn no_character_is_claimed_by_two_caps() {
        let mut seen = HashSet::new();
        for key in keys() {
            for char in key.chars {
                assert!(seen.insert(*char), "{char:?} is claimed by two caps");
            }
        }
    }

    #[test]
    fn slots_fill_the_width_exactly() {
        for width in FULL_MIN_WIDTH..=PREFERRED_WIDTH {
            for row in ROWS {
                let edges = slot_edges(row, width);
                assert_eq!(*edges.last().unwrap(), width, "row overruns at {width}");
                for pair in edges.windows(2) {
                    // Two borders and at least one inner column.
                    assert!(pair[1] - pair[0] >= 3, "cap too narrow at {width}");
                }
            }
        }
    }

    #[test]
    fn legends_fit_their_caps() {
        // A caption or glyph typo would show up as a legend wider than its cap.
        for width in FULL_MIN_WIDTH..=PREFERRED_WIDTH {
            let gap = gap(width);
            for row in ROWS {
                let edges = slot_edges(row, width);
                for (index, key) in row.iter().enumerate() {
                    let inner = (edges[index + 1] - edges[index] - gap).saturating_sub(2);
                    assert!(
                        legend(key, inner).width() <= usize::from(inner),
                        "legend overruns its cap at {width}"
                    );
                }
            }
        }
    }

    #[test]
    fn glyphs_fit_the_narrowest_cap_they_can_occupy() {
        // Guards the ambiguous-width risk on ⌘ ⌥ ⌃ ⇧ ⇪ ⇥ ⌫ ↩ and the arrows.
        let gap = gap(FULL_MIN_WIDTH);
        for row in ROWS {
            let edges = slot_edges(row, FULL_MIN_WIDTH);
            for (index, key) in row.iter().enumerate() {
                let inner = (edges[index + 1] - edges[index] - gap).saturating_sub(2);
                assert!(
                    key.glyph.width() <= usize::from(inner),
                    "glyph {:?} cannot fit its narrowest cap",
                    key.glyph
                );
            }
        }
    }

    #[test]
    fn shifted_legends_resolve_to_their_base_cap() {
        for (typed, base) in [
            ('!', '1'),
            ('?', '/'),
            ('{', '['),
            ('~', '`'),
            ('A', 'a'),
            ('a', 'a'),
            ('1', '1'),
        ] {
            assert_eq!(
                canonical(typed),
                base,
                "{typed:?} should file under {base:?}"
            );
        }
    }

    #[test]
    fn requires_shift_matches_the_shifted_legends() {
        for (base, shifted) in SHIFTED {
            assert!(requires_shift(*shifted), "{shifted:?} needs shift");
            assert!(!requires_shift(*base), "{base:?} does not need shift");
        }
        for letter in 'a'..='z' {
            assert!(!requires_shift(letter));
            assert!(requires_shift(letter.to_ascii_uppercase()));
        }
        assert!(!requires_shift(' '));
        assert!(!requires_shift('\n'));
    }

    #[test]
    fn every_typeable_character_has_exactly_one_cap() {
        let owned: HashSet<char> = keys().flat_map(|key| key.chars.iter().copied()).collect();
        let typeable = (' '..='~')
            .chain(['\n', '\t', BACKSPACE])
            .map(canonical)
            .collect::<HashSet<_>>();
        for char in typeable {
            assert!(owned.contains(&char), "{char:?} has no cap");
        }
    }

    #[test]
    fn tier_selection() {
        for (width, height, want) in [
            (100, 30, Tier::Full),
            (80, 16, Tier::Full),
            (80, 15, Tier::Full),
            (80, 14, Tier::Flat),
            (59, 30, Tier::Flat),
            (40, 6, Tier::Flat),
            (40, 4, Tier::Hidden),
            (29, 20, Tier::Hidden),
            (0, 0, Tier::Hidden),
        ] {
            assert_eq!(tier(width, height), want, "tier({width}, {height})");
        }
    }

    #[test]
    fn the_board_snaps_to_whole_columns_per_key() {
        for available in FLAT_MIN_WIDTH..=300u16 {
            let width = board_width(available);
            assert_eq!(width % 15, 0, "{width} does not divide into 15u");
            assert!(
                width <= available.min(PREFERRED_WIDTH),
                "wider than allowed"
            );
            // Snapping must never undercut the tier the caller already chose.
            match tier(available, u16::MAX) {
                Tier::Full => assert!(width >= FULL_MIN_WIDTH, "dropped below full at {available}"),
                Tier::Flat => assert!(width >= FLAT_MIN_WIDTH, "dropped below flat at {available}"),
                Tier::Hidden => {}
            }
        }
    }

    #[test]
    fn desired_height_matches_the_tier_it_predicts() {
        for width in 0..=200u16 {
            assert_eq!(desired_height(width), tier(width, u16::MAX).height());
        }
    }
}
