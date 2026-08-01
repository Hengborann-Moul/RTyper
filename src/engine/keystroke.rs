use std::time::Duration;

#[derive(Debug, Clone)]
pub struct Keystroke {
    pub expected: Option<char>,
    pub actual: Option<char>,
    pub at: Duration,
    pub correct: bool,
}
