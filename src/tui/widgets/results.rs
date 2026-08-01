use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
};

use crate::engine::Metrics;

pub fn render(frame: &mut Frame, area: Rect, metrics: &Metrics, average: Option<f64>) {
    let columns = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(5), Constraint::Min(3)])
        .split(area);
    let delta = average.map(|value| metrics.net_wpm - value);
    let delta_text = delta
        .map(|value| format!("{value:+.1} WPM vs rolling 10-session average"))
        .unwrap_or_else(|| "First recorded session".to_string());
    let summary = vec![
        Line::from(Span::styled(
            " Test complete ",
            Style::default()
                .add_modifier(Modifier::BOLD)
                .fg(Color::Cyan),
        )),
        Line::from(format!(
            "NET {:.1} WPM   RAW {:.1} WPM   ACC {:.1}%   CONS {:.1}%",
            metrics.net_wpm, metrics.raw_wpm, metrics.accuracy, metrics.consistency
        )),
        Line::from(delta_text),
    ];
    frame.render_widget(
        Paragraph::new(summary).block(Block::default().borders(Borders::ALL).title(" Results ")),
        columns[0],
    );
    let slowest = metrics
        .keys
        .iter()
        .take(5)
        .map(|key| {
            format!(
                "{} ({:.0}ms, {} misses)",
                key.key, key.mean_latency_ms, key.misses
            )
        })
        .collect::<Vec<_>>()
        .join("  ");
    frame.render_widget(
        Paragraph::new(vec![
            Line::from("Problem keys: "),
            Line::from(slowest),
            Line::from("Tab retry  ·  Enter new text  ·  h history  ·  q quit"),
        ])
        .block(Block::default().borders(Borders::ALL)),
        columns[1],
    );
}
