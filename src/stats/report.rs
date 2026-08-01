use std::path::Path;

use anyhow::Result;

use crate::storage::{KeySummary, Storage, StoredSession};

pub fn stats(path: &Path, last: Option<usize>, keys: bool) -> Result<()> {
    let storage = Storage::open(path)?;
    if keys {
        print_keys(&storage.key_stats()?);
        return Ok(());
    }
    let sessions = storage.all()?;
    println!("RTyper stats");
    println!("  sessions: {}", sessions.len());
    let total_ms: i64 = sessions.iter().map(|session| session.duration_ms).sum();
    println!("  total time: {}", format_duration(total_ms));
    if let Some(best) = sessions
        .iter()
        .map(|session| session.wpm_net)
        .max_by(f64::total_cmp)
    {
        println!("  personal best: {:.1} WPM", best);
    }
    if !sessions.is_empty() {
        let average =
            sessions.iter().map(|session| session.wpm_net).sum::<f64>() / sessions.len() as f64;
        println!("  average: {:.1} WPM", average);
        println!("  trend: {}", sparkline(&sessions));
    }
    if let Some(limit) = last {
        print_sessions(&storage.recent(limit)?);
    }
    Ok(())
}

pub fn history(path: &Path, since: &str) -> Result<()> {
    let storage = Storage::open(path)?;
    let days = since.trim_end_matches('d').parse::<i64>().unwrap_or(30);
    let sessions = storage
        .all()?
        .into_iter()
        .filter(|session| {
            chrono::DateTime::parse_from_rfc3339(&session.started_at)
                .map(|date| {
                    (chrono::Utc::now() - date.with_timezone(&chrono::Utc)).num_days() <= days
                })
                .unwrap_or(true)
        })
        .collect::<Vec<_>>();
    println!("Last {days} days: {}", sparkline(&sessions));
    print_sessions(&sessions);
    Ok(())
}

pub fn export(path: &Path, format: &str) -> Result<()> {
    let storage = Storage::open(path)?;
    let sessions = storage.all()?;
    match format {
        "csv" => {
            println!("id,started_at,mode,corpus,wpm_net,wpm_raw,accuracy,consistency");
            for session in sessions {
                println!(
                    "{},{},{},{},{:.2},{:.2},{:.2},{:.2}",
                    session.id,
                    session.started_at,
                    session.mode,
                    session.corpus,
                    session.wpm_net,
                    session.wpm_raw,
                    session.accuracy,
                    session.consistency
                );
            }
        }
        _ => println!("{}", serde_json::to_string_pretty(&sessions)?),
    }
    Ok(())
}

fn print_sessions(sessions: &[StoredSession]) {
    if sessions.is_empty() {
        return;
    }
    println!("\n ID  DATE                    MODE     NET     RAW     ACC");
    for session in sessions {
        println!(
            " {:>2}  {:<22} {:<8} {:>5.1}   {:>5.1}  {:>5.1}%",
            session.id,
            session.started_at,
            session.mode,
            session.wpm_net,
            session.wpm_raw,
            session.accuracy
        );
    }
}

fn print_keys(keys: &[KeySummary]) {
    println!("KEY  HITS  MISS  LATENCY");
    for key in keys.iter().take(20) {
        println!(
            "{:<3}  {:>4}  {:>4}  {:>7.1} ms",
            key.key, key.hits, key.misses, key.mean_latency_ms
        );
    }
}

pub fn sparkline(sessions: &[StoredSession]) -> String {
    let bars = ['▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];
    let values: Vec<f64> = sessions
        .iter()
        .rev()
        .map(|session| session.wpm_net)
        .collect();
    let Some(min) = values.iter().copied().reduce(f64::min) else {
        return String::new();
    };
    let max = values.iter().copied().reduce(f64::max).unwrap_or(min);
    values
        .iter()
        .map(|value| {
            let index = if (max - min).abs() < f64::EPSILON {
                4
            } else {
                (((value - min) / (max - min)) * 7.0).round() as usize
            };
            bars[index.min(bars.len() - 1)]
        })
        .collect()
}

fn format_duration(milliseconds: i64) -> String {
    let minutes = milliseconds / 60_000;
    let seconds = (milliseconds / 1_000) % 60;
    format!("{minutes}m {seconds:02}s")
}
