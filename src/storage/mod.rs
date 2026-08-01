mod queries;
mod schema;

use std::path::Path;

use anyhow::Result;
use rusqlite::Connection;

pub use queries::{KeySummary, SessionRecord, StoredSession};

pub struct Storage {
    pub connection: Connection,
}

impl Storage {
    pub fn open(path: &Path) -> Result<Self> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let connection = Connection::open(path)?;
        schema::migrate(&connection)?;
        Ok(Self { connection })
    }

    pub fn insert_session(&self, record: &SessionRecord) -> Result<i64> {
        queries::insert_session(&self.connection, record)
    }
    pub fn recent(&self, limit: usize) -> Result<Vec<StoredSession>> {
        queries::recent(&self.connection, limit)
    }
    pub fn all(&self) -> Result<Vec<StoredSession>> {
        queries::recent(&self.connection, usize::MAX)
    }
    pub fn key_stats(&self) -> Result<Vec<KeySummary>> {
        queries::key_stats(&self.connection)
    }
    pub fn rolling_average(&self, limit: usize) -> Result<Option<f64>> {
        queries::rolling_average(&self.connection, limit)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::{Input, Metrics, TypingSession};
    use chrono::Utc;
    use std::time::{Duration, Instant};

    /// Drives a whole session the way the TUI does — including a typo and a
    /// correction — then persists and reads it back.
    #[test]
    fn a_typed_session_round_trips_through_the_database() {
        let directory = tempfile::tempdir().expect("temp dir");
        let storage = Storage::open(&directory.path().join("rtyper.db")).expect("open db");

        let start = Instant::now();
        let mut session = TypingSession::new("fn main");
        let script = [
            Input::Char('f'),
            Input::Char('x'), // typo
            Input::Backspace,
            Input::Char('n'), // corrected
            Input::Char(' '),
            Input::Char('m'),
            Input::Char('a'),
            Input::Char('i'),
            Input::Char('n'),
        ];
        for (index, input) in script.into_iter().enumerate() {
            session.handle(
                input,
                start + Duration::from_millis((index as u64 + 1) * 100),
            );
        }
        assert!(session.is_finished());

        let metrics = Metrics::from_session(&session, 60_000);
        assert_eq!(metrics.backspaces, 1);
        assert_eq!(metrics.errors_uncorrected, 0);
        assert_eq!(metrics.chars_correct, 7);

        storage
            .insert_session(&SessionRecord {
                started_at: Utc::now(),
                mode: "code".to_string(),
                corpus: "rust: hello world".to_string(),
                language: Some("rust".to_string()),
                metrics: metrics.clone(),
            })
            .expect("insert");

        let stored = storage.recent(10).expect("recent");
        assert_eq!(stored.len(), 1);
        let row = &stored[0];
        // The corpus label survives instead of being overwritten with a default.
        assert_eq!(row.corpus, "rust: hello world");
        assert_eq!(row.language.as_deref(), Some("rust"));
        assert_eq!(row.backspaces, 1);
        assert_eq!(row.chars_correct, 7);
        assert_eq!(row.mode, "code");

        let keys = storage.key_stats().expect("key stats");
        // The typo is attributed to the key that was missed, not the slip.
        let n = keys.iter().find(|key| key.key == "n").expect("key n");
        assert_eq!(n.misses, 1);
        assert!(!keys.iter().any(|key| key.key == "x"));

        assert!(storage.rolling_average(10).expect("average").is_some());
    }
}
