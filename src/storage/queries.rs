use chrono::{DateTime, Utc};
use rusqlite::{Connection, params};
use serde::Serialize;

use crate::engine::Metrics;

#[derive(Debug, Clone, Serialize)]
pub struct SessionRecord {
    pub started_at: DateTime<Utc>,
    pub mode: String,
    pub corpus: String,
    pub language: Option<String>,
    pub metrics: Metrics,
}

#[derive(Debug, Clone, Serialize)]
pub struct StoredSession {
    pub id: i64,
    pub started_at: String,
    pub duration_ms: i64,
    pub mode: String,
    pub corpus: String,
    pub language: Option<String>,
    pub wpm_net: f64,
    pub wpm_raw: f64,
    pub accuracy: f64,
    pub consistency: f64,
    pub chars_correct: i64,
    pub chars_typed: i64,
    pub errors_uncorrected: i64,
    pub backspaces: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct KeySummary {
    pub key: String,
    pub hits: i64,
    pub misses: i64,
    pub mean_latency_ms: f64,
}

pub fn insert_session(connection: &Connection, record: &SessionRecord) -> anyhow::Result<i64> {
    let tx = connection.unchecked_transaction()?;
    tx.execute(
        "INSERT INTO sessions (started_at, duration_ms, mode, corpus, language, wpm_net, wpm_raw, accuracy, consistency, chars_correct, chars_typed, errors_uncorrected, backspaces)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
        params![
            record.started_at.to_rfc3339(),
            record.metrics.duration_ms as i64,
            record.mode,
            record.corpus,
            record.language,
            record.metrics.net_wpm,
            record.metrics.raw_wpm,
            record.metrics.accuracy,
            record.metrics.consistency,
            record.metrics.chars_correct as i64,
            record.metrics.chars_typed as i64,
            record.metrics.errors_uncorrected as i64,
            record.metrics.backspaces as i64,
        ],
    )?;
    let id = tx.last_insert_rowid();
    for (second, wpm) in record.metrics.wpm_samples.iter().enumerate() {
        tx.execute(
            "INSERT INTO wpm_samples(session_id, second, wpm) VALUES (?1, ?2, ?3)",
            params![id, second as i64, wpm],
        )?;
    }
    for key in &record.metrics.keys {
        tx.execute("INSERT INTO key_stats(session_id, key, hits, misses, mean_latency_ms) VALUES (?1, ?2, ?3, ?4, ?5)", params![id, key.key, key.hits as i64, key.misses as i64, key.mean_latency_ms])?;
    }
    tx.commit()?;
    Ok(id)
}

pub fn recent(connection: &Connection, limit: usize) -> anyhow::Result<Vec<StoredSession>> {
    let mut statement = connection.prepare(
        "SELECT id, started_at, duration_ms, mode, corpus, language, wpm_net, wpm_raw, accuracy, consistency, chars_correct, chars_typed, errors_uncorrected, backspaces
         FROM sessions ORDER BY id DESC LIMIT ?1",
    )?;
    let rows = statement.query_map(params![limit as i64], |row| {
        Ok(StoredSession {
            id: row.get(0)?,
            started_at: row.get(1)?,
            duration_ms: row.get(2)?,
            mode: row.get(3)?,
            corpus: row.get(4)?,
            language: row.get(5)?,
            wpm_net: row.get(6)?,
            wpm_raw: row.get(7)?,
            accuracy: row.get(8)?,
            consistency: row.get(9)?,
            chars_correct: row.get(10)?,
            chars_typed: row.get(11)?,
            errors_uncorrected: row.get(12)?,
            backspaces: row.get(13)?,
        })
    })?;
    Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
}

pub fn key_stats(connection: &Connection) -> anyhow::Result<Vec<KeySummary>> {
    let mut statement = connection.prepare(
        "SELECT key, SUM(hits), SUM(misses), AVG(mean_latency_ms) FROM key_stats GROUP BY key ORDER BY (SUM(misses) * -1), AVG(mean_latency_ms) DESC",
    )?;
    let rows = statement.query_map([], |row| {
        Ok(KeySummary {
            key: row.get(0)?,
            hits: row.get(1)?,
            misses: row.get(2)?,
            mean_latency_ms: row.get(3)?,
        })
    })?;
    Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
}

pub fn rolling_average(connection: &Connection, limit: usize) -> anyhow::Result<Option<f64>> {
    let value = connection.query_row(
        "SELECT AVG(wpm_net) FROM (SELECT wpm_net FROM sessions ORDER BY id DESC LIMIT ?1)",
        params![limit as i64],
        |row| row.get::<_, Option<f64>>(0),
    )?;
    Ok(value)
}
