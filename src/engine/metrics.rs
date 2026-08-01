use serde::Serialize;
use std::collections::HashMap;

use super::{CharState, Keystroke, TypingSession};

#[derive(Debug, Clone, Serialize)]
pub struct KeyMetric {
    pub key: String,
    pub hits: u64,
    pub misses: u64,
    pub mean_latency_ms: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct Metrics {
    pub duration_ms: u64,
    pub gross_wpm: f64,
    pub net_wpm: f64,
    pub raw_wpm: f64,
    pub accuracy: f64,
    pub consistency: f64,
    pub chars_correct: u64,
    pub chars_typed: u64,
    pub errors_uncorrected: u64,
    pub backspaces: u64,
    pub total_keystrokes: u64,
    pub wpm_samples: Vec<f64>,
    pub keys: Vec<KeyMetric>,
}

impl Metrics {
    pub fn from_session(session: &TypingSession, duration_ms: u64) -> Self {
        Self::from_parts(
            session.states(),
            session.keystrokes(),
            session.backspaces(),
            duration_ms,
        )
    }

    /// Cheaper variant for the per-frame metrics bar: skips the per-key
    /// aggregation, which is only ever shown on the results screen.
    pub fn live(session: &TypingSession, duration_ms: u64) -> Self {
        Self::build(
            session.states(),
            session.keystrokes(),
            session.backspaces(),
            duration_ms,
            false,
        )
    }

    pub fn from_parts(
        states: &[CharState],
        strokes: &[Keystroke],
        backspaces: u64,
        duration_ms: u64,
    ) -> Self {
        Self::build(states, strokes, backspaces, duration_ms, true)
    }

    fn build(
        states: &[CharState],
        strokes: &[Keystroke],
        backspaces: u64,
        duration_ms: u64,
        with_keys: bool,
    ) -> Self {
        let minutes = (duration_ms.max(1) as f64) / 60_000.0;
        // `Skipped` is auto-filled indentation the user never typed, so it earns
        // no credit.
        let chars_correct = states
            .iter()
            .filter(|state| matches!(state, CharState::Correct | CharState::Fixed))
            .count() as u64;
        let errors_uncorrected = states
            .iter()
            .filter(|state| **state == CharState::Wrong)
            .count() as u64;
        let chars_typed = strokes
            .iter()
            .filter(|stroke| stroke.actual.is_some())
            .count() as u64;
        let correct_keystrokes = strokes.iter().filter(|stroke| stroke.correct).count() as u64;
        let gross_wpm = chars_correct as f64 / 5.0 / minutes;
        let raw_wpm = chars_typed as f64 / 5.0 / minutes;
        // Backspaces are not keystrokes here: fixing a typo costs time, not
        // accuracy.
        let accuracy = if strokes.is_empty() {
            100.0
        } else {
            correct_keystrokes as f64 / strokes.len() as f64 * 100.0
        };
        // Net WPM subtracts an error *rate*, not a raw count, so the penalty is
        // comparable across test durations.
        let net_wpm = (gross_wpm - errors_uncorrected as f64 / minutes).max(0.0);
        let wpm_samples = samples(strokes, duration_ms);
        let consistency = consistency(&wpm_samples);
        let keys = if with_keys {
            key_metrics(strokes)
        } else {
            Vec::new()
        };
        Self {
            duration_ms,
            gross_wpm,
            net_wpm,
            raw_wpm,
            accuracy,
            consistency,
            chars_correct,
            chars_typed,
            errors_uncorrected,
            backspaces,
            total_keystrokes: strokes.len() as u64,
            wpm_samples,
            keys,
        }
    }
}

fn samples(strokes: &[Keystroke], duration_ms: u64) -> Vec<f64> {
    let seconds = ((duration_ms.max(1) as f64) / 1000.0).ceil() as usize;
    let mut correct = vec![0_u64; seconds.max(1)];
    for stroke in strokes.iter().filter(|stroke| stroke.correct) {
        let index = (stroke.at.as_millis() as usize / 1000).min(correct.len() - 1);
        correct[index] += 1;
    }
    // chars/sec -> WPM: * 60 seconds / 5 chars per word.
    correct
        .into_iter()
        .map(|count| count as f64 * 12.0)
        .collect()
}

fn consistency(samples: &[f64]) -> f64 {
    // Keep idle seconds *inside* the run — a mid-test stall is exactly what
    // consistency should expose — but ignore trailing idle time after the last
    // keystroke, which is just an early finish.
    let Some(last_active) = samples.iter().rposition(|sample| *sample > 0.0) else {
        return 100.0;
    };
    let window = &samples[..=last_active];
    if window.len() < 2 {
        return 100.0;
    }
    let mean = window.iter().sum::<f64>() / window.len() as f64;
    if mean <= 0.0 {
        return 100.0;
    }
    let variance = window
        .iter()
        .map(|value| (value - mean).powi(2))
        .sum::<f64>()
        / window.len() as f64;
    (100.0 * (1.0 - variance.sqrt() / mean)).clamp(0.0, 100.0)
}

fn key_metrics(strokes: &[Keystroke]) -> Vec<KeyMetric> {
    let mut grouped: HashMap<String, (u64, u64, Vec<u128>)> = HashMap::new();
    let mut last_by_key: HashMap<String, u128> = HashMap::new();
    for stroke in strokes {
        let Some(actual) = stroke.actual else {
            continue;
        };
        // Group by the key the user was *meant* to hit where we know it, so a
        // miss is attributed to the target key rather than the slip.
        let key = stroke.expected.unwrap_or(actual).to_string();
        let entry = grouped.entry(key.clone()).or_insert((0, 0, Vec::new()));
        if stroke.correct {
            entry.0 += 1;
        } else {
            entry.1 += 1;
        }
        if let Some(previous) = last_by_key.insert(key, stroke.at.as_millis()) {
            entry.2.push(stroke.at.as_millis().saturating_sub(previous));
        }
    }
    let mut result: Vec<KeyMetric> = grouped
        .into_iter()
        .map(|(key, (hits, misses, latencies))| KeyMetric {
            key,
            hits,
            misses,
            mean_latency_ms: if latencies.is_empty() {
                0.0
            } else {
                latencies.iter().sum::<u128>() as f64 / latencies.len() as f64
            },
        })
        .collect();
    result.sort_by(|left, right| {
        right
            .misses
            .cmp(&left.misses)
            .then_with(|| right.mean_latency_ms.total_cmp(&left.mean_latency_ms))
    });
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::{Input, TypingSession};
    use std::time::{Duration, Instant};

    fn type_all(text: &str, typed: &str) -> TypingSession {
        let start = Instant::now();
        let mut session = TypingSession::new(text);
        for (index, character) in typed.chars().enumerate() {
            session.handle(
                Input::Char(character),
                start + Duration::from_millis((index as u64 + 1) * 1000),
            );
        }
        session
    }

    #[test]
    fn golden_metrics_are_stable() {
        let session = type_all("hello", "hello");
        let metrics = Metrics::from_session(&session, 5_000);
        assert_eq!(metrics.chars_correct, 5);
        assert_eq!(metrics.chars_typed, 5);
        assert_eq!(metrics.accuracy, 100.0);
        assert!((metrics.gross_wpm - 12.0).abs() < 1e-9);
        assert!((metrics.net_wpm - 12.0).abs() < 1e-9);
    }

    #[test]
    fn backspace_does_not_reduce_accuracy() {
        let start = Instant::now();
        let mut session = TypingSession::new("ab");
        session.handle(Input::Char('x'), start + Duration::from_millis(100));
        session.handle(Input::Backspace, start + Duration::from_millis(200));
        session.handle(Input::Char('a'), start + Duration::from_millis(300));
        session.handle(Input::Char('b'), start + Duration::from_millis(400));

        let metrics = Metrics::from_session(&session, 1_000);
        // Three character keystrokes, two of them correct. The backspace is
        // reported separately and stays out of the denominator.
        assert_eq!(metrics.total_keystrokes, 3);
        assert_eq!(metrics.backspaces, 1);
        assert!((metrics.accuracy - 200.0 / 3.0).abs() < 1e-9);
        assert_eq!(metrics.errors_uncorrected, 0);
        assert_eq!(metrics.chars_correct, 2);
    }

    #[test]
    fn skipped_indentation_earns_no_credit() {
        // Eleven characters, but only "x", "\n" and "y" are ever typed.
        let session = type_all("x\n        y", "x\ny");
        let metrics = Metrics::from_session(&session, 60_000);
        assert!(session.is_finished());
        assert_eq!(metrics.chars_correct, 3);
        assert_eq!(metrics.chars_typed, 3);
    }

    #[test]
    fn net_wpm_penalty_scales_with_duration() {
        // 300 correct characters (60 words) with one uncorrected error.
        let mut states = vec![CharState::Correct; 300];
        states.push(CharState::Wrong);

        let one_minute = Metrics::from_parts(&states, &[], 0, 60_000);
        let five_minutes = Metrics::from_parts(&states, &[], 0, 300_000);

        assert!((one_minute.gross_wpm - 60.0).abs() < 1e-9);
        assert!((five_minutes.gross_wpm - 12.0).abs() < 1e-9);

        // The error costs a full word-per-minute over one minute, but only a
        // fifth of that spread across five. Subtracting the raw count instead
        // would wrongly give 11.0 here.
        assert!((one_minute.net_wpm - 59.0).abs() < 1e-9);
        assert!((five_minutes.net_wpm - 11.8).abs() < 1e-9);
    }

    #[test]
    fn a_mid_test_stall_hurts_consistency() {
        let steady = consistency(&[60.0, 60.0, 60.0, 60.0]);
        let stalled = consistency(&[60.0, 0.0, 0.0, 60.0]);
        assert!((steady - 100.0).abs() < 1e-9);
        assert!(stalled < 20.0, "stalled consistency was {stalled}");
    }

    #[test]
    fn trailing_idle_time_does_not_hurt_consistency() {
        // Finished early: the zeros after the last keystroke are not a stall.
        let finished_early = consistency(&[60.0, 60.0, 60.0, 0.0, 0.0, 0.0]);
        assert!((finished_early - 100.0).abs() < 1e-9);
    }
}
