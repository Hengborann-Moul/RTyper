use std::time::{Duration, Instant};

use super::Keystroke;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CharState {
    Pending,
    Correct,
    Wrong,
    Fixed,
    /// Indentation the session filled in automatically; never typed by the user
    /// and never counted toward the score.
    Skipped,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Input {
    Char(char),
    Backspace,
    Escape,
}

#[derive(Debug)]
pub struct TypingSession {
    target: Vec<char>,
    states: Vec<CharState>,
    was_wrong: Vec<bool>,
    cursor: usize,
    /// `None` until the first character is typed, so reading the prompt costs
    /// the typist nothing.
    started: Option<Instant>,
    keystrokes: Vec<Keystroke>,
    backspaces: u64,
    finished: bool,
}

impl TypingSession {
    pub fn new(target: impl Into<String>) -> Self {
        let target: Vec<char> = target.into().chars().collect();
        let mut session = Self {
            states: vec![CharState::Pending; target.len()],
            was_wrong: vec![false; target.len()],
            target,
            cursor: 0,
            started: None,
            keystrokes: Vec::new(),
            backspaces: 0,
            finished: false,
        };
        session.consume_indentation();
        session
    }

    pub fn target(&self) -> &[char] {
        &self.target
    }
    pub fn states(&self) -> &[CharState] {
        &self.states
    }
    pub fn cursor(&self) -> usize {
        self.cursor
    }
    pub fn keystrokes(&self) -> &[Keystroke] {
        &self.keystrokes
    }
    pub fn backspaces(&self) -> u64 {
        self.backspaces
    }
    pub fn has_started(&self) -> bool {
        self.started.is_some()
    }
    pub fn elapsed(&self, now: Instant) -> Duration {
        self.started
            .map(|started| now.saturating_duration_since(started))
            .unwrap_or_default()
    }
    pub fn is_finished(&self) -> bool {
        self.finished
    }
    pub fn next_char(&self) -> Option<char> {
        self.target.get(self.cursor).copied()
    }
    pub fn stop(&mut self) {
        self.finished = true;
    }

    pub fn handle(&mut self, input: Input, now: Instant) -> bool {
        if input == Input::Escape {
            self.finished = true;
            return true;
        }
        if self.finished {
            return false;
        }
        match input {
            Input::Char(actual) => {
                // The clock starts on the first real character, not on construction.
                let started = *self.started.get_or_insert(now);
                let at = now.saturating_duration_since(started);
                let correct = self.type_char(actual, at);
                self.consume_indentation();
                if self.cursor >= self.target.len() {
                    self.finished = true;
                }
                correct
            }
            Input::Backspace => {
                self.backspace();
                false
            }
            Input::Escape => unreachable!("handled above"),
        }
    }

    fn type_char(&mut self, actual: char, at: Duration) -> bool {
        let expected = self.next_char();
        let correct = expected == Some(actual);
        self.keystrokes.push(Keystroke {
            expected,
            actual: Some(actual),
            at,
            correct,
        });
        if self.cursor < self.target.len() {
            self.states[self.cursor] = if correct {
                if self.was_wrong[self.cursor] {
                    CharState::Fixed
                } else {
                    CharState::Correct
                }
            } else {
                self.was_wrong[self.cursor] = true;
                CharState::Wrong
            };
            self.cursor += 1;
        }
        correct
    }

    /// Backspace rewinds the cursor. It is deliberately *not* recorded as a
    /// keystroke: the typo already cost accuracy, and correcting it should cost
    /// time only. `was_wrong` is left intact so the retyped character still
    /// scores as `Fixed`.
    fn backspace(&mut self) {
        if self.cursor == 0 {
            return;
        }
        self.backspaces += 1;
        self.finished = false;
        loop {
            self.cursor -= 1;
            let was_skipped = self.states[self.cursor] == CharState::Skipped;
            self.states[self.cursor] = CharState::Pending;
            // Auto-filled indentation was never typed, so skate back over it to
            // the last character the user actually entered.
            if !was_skipped || self.cursor == 0 {
                break;
            }
        }
        if self.cursor == 0 {
            self.consume_indentation();
        }
    }

    fn consume_indentation(&mut self) {
        while let Some(&character) = self.target.get(self.cursor) {
            if character != ' ' {
                break;
            }
            let mut line_start = self.cursor;
            while line_start > 0 && self.target[line_start - 1] != '\n' {
                line_start -= 1;
            }
            let is_indentation = self.target[line_start..self.cursor]
                .iter()
                .all(|previous| *previous == ' ');
            let is_trailing = self.target[self.cursor..]
                .iter()
                .take_while(|next| **next != '\n')
                .all(|next| *next == ' ');
            if !is_indentation && !is_trailing {
                break;
            }
            self.states[self.cursor] = CharState::Skipped;
            self.cursor += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retyped_character_is_marked_fixed_only_after_retyping() {
        let start = Instant::now();
        let mut session = TypingSession::new("ab");
        session.handle(Input::Char('x'), start + Duration::from_millis(100));
        assert_eq!(session.states()[0], CharState::Wrong);

        session.handle(Input::Backspace, start + Duration::from_millis(200));
        // Backspacing alone does not count as a correction.
        assert_eq!(session.states()[0], CharState::Pending);

        session.handle(Input::Char('a'), start + Duration::from_millis(300));
        assert_eq!(session.states()[0], CharState::Fixed);

        session.handle(Input::Char('b'), start + Duration::from_millis(400));
        assert!(session.is_finished());
        assert_eq!(session.backspaces(), 1);
        // Backspace is not a keystroke: only the three characters are logged.
        assert_eq!(session.keystrokes().len(), 3);
    }

    #[test]
    fn skips_leading_code_indentation() {
        let start = Instant::now();
        let mut session = TypingSession::new("x\n    y");
        session.handle(Input::Char('x'), start + Duration::from_millis(1));
        session.handle(Input::Char('\n'), start + Duration::from_millis(2));
        assert_eq!(session.cursor(), 6);
        assert_eq!(session.next_char(), Some('y'));
        assert!(
            session.states()[2..6]
                .iter()
                .all(|state| *state == CharState::Skipped)
        );
    }

    #[test]
    fn clock_starts_on_first_character_not_construction() {
        let start = Instant::now();
        let session = TypingSession::new("abc");
        assert!(!session.has_started());
        // Ten seconds of reading the prompt cost nothing.
        assert_eq!(
            session.elapsed(start + Duration::from_secs(10)),
            Duration::ZERO
        );

        let mut session = session;
        session.handle(Input::Char('a'), start + Duration::from_secs(10));
        assert!(session.has_started());
        assert_eq!(
            session.elapsed(start + Duration::from_secs(13)),
            Duration::from_secs(3)
        );
    }

    #[test]
    fn backspace_at_start_is_a_clean_no_op() {
        let start = Instant::now();
        let mut session = TypingSession::new("ab");
        session.handle(Input::Backspace, start);
        assert_eq!(session.cursor(), 0);
        assert!(session.keystrokes().is_empty());
        assert_eq!(session.backspaces(), 0);
        assert!(!session.has_started());
    }

    #[test]
    fn backspace_crosses_a_line_break_past_skipped_indentation() {
        let start = Instant::now();
        let mut session = TypingSession::new("x\n    y");
        session.handle(Input::Char('x'), start + Duration::from_millis(1));
        session.handle(Input::Char('\n'), start + Duration::from_millis(2));
        assert_eq!(session.cursor(), 6);

        session.handle(Input::Backspace, start + Duration::from_millis(3));
        // Lands on the newline — the last character actually typed — not on the
        // auto-filled indentation.
        assert_eq!(session.cursor(), 1);
        assert_eq!(session.next_char(), Some('\n'));
        assert!(
            session.states()[2..6]
                .iter()
                .all(|state| *state == CharState::Pending)
        );

        // Retyping the newline re-skips the indentation.
        session.handle(Input::Char('\n'), start + Duration::from_millis(4));
        assert_eq!(session.cursor(), 6);
    }

    #[test]
    fn leading_indentation_is_restored_after_rewinding_to_the_start() {
        let start = Instant::now();
        let mut session = TypingSession::new("    ab");
        assert_eq!(session.cursor(), 4);
        session.handle(Input::Char('a'), start + Duration::from_millis(1));
        assert_eq!(session.cursor(), 5);
        session.handle(Input::Backspace, start + Duration::from_millis(2));
        assert_eq!(session.cursor(), 4);
        assert_eq!(session.next_char(), Some('a'));

        // Rewinding past the first real character re-skips the leading
        // indentation rather than stranding the cursor on spaces to retype.
        session.handle(Input::Backspace, start + Duration::from_millis(3));
        assert_eq!(session.cursor(), 4);
        assert_eq!(session.next_char(), Some('a'));
        assert!(
            session.states()[0..4]
                .iter()
                .all(|state| *state == CharState::Skipped)
        );
    }
}
