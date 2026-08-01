use anyhow::Result;
use rusqlite::Connection;

pub fn migrate(connection: &Connection) -> Result<()> {
    connection.execute_batch(
        "PRAGMA foreign_keys = ON;
         CREATE TABLE IF NOT EXISTS meta (key TEXT PRIMARY KEY, value TEXT NOT NULL);
         CREATE TABLE IF NOT EXISTS sessions (
           id INTEGER PRIMARY KEY,
           started_at TEXT NOT NULL,
           duration_ms INTEGER NOT NULL,
           mode TEXT NOT NULL,
           corpus TEXT NOT NULL,
           language TEXT,
           wpm_net REAL NOT NULL,
           wpm_raw REAL NOT NULL,
           accuracy REAL NOT NULL,
           consistency REAL NOT NULL,
           chars_correct INTEGER NOT NULL,
           chars_typed INTEGER NOT NULL,
           errors_uncorrected INTEGER NOT NULL,
           backspaces INTEGER NOT NULL
         );
         CREATE TABLE IF NOT EXISTS wpm_samples (
           session_id INTEGER NOT NULL,
           second INTEGER NOT NULL,
           wpm REAL NOT NULL,
           FOREIGN KEY(session_id) REFERENCES sessions(id) ON DELETE CASCADE
         );
         CREATE TABLE IF NOT EXISTS key_stats (
           session_id INTEGER NOT NULL,
           key TEXT NOT NULL,
           hits INTEGER NOT NULL,
           misses INTEGER NOT NULL,
           mean_latency_ms REAL NOT NULL,
           FOREIGN KEY(session_id) REFERENCES sessions(id) ON DELETE CASCADE
         );
         INSERT OR IGNORE INTO meta(key, value) VALUES ('schema_version', '1');",
    )?;
    Ok(())
}
