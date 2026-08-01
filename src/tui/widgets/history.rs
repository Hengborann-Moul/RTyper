use ratatui::{
    Frame,
    layout::Rect,
    style::{Color, Style},
    text::Line,
    widgets::{Block, Borders, Paragraph},
};

use crate::stats::report::sparkline;
use crate::storage::StoredSession;

pub fn render(frame: &mut Frame, area: Rect, sessions: &[StoredSession]) {
    let mut lines = vec![
        Line::from(styled(" History ", Color::Cyan)),
        Line::from(format!("WPM trend: {}", sparkline(sessions))),
        Line::from(" ID  DATE                  MODE       NET     ACC"),
    ];
    lines.extend(sessions.iter().take(20).map(|session| {
        Line::from(format!(
            " {:>2}  {:<20} {:<9} {:>5.1}  {:>5.1}%",
            session.id, session.started_at, session.mode, session.wpm_net, session.accuracy
        ))
    }));
    lines.push(Line::from("Esc or h back  ·  q quit"));
    frame.render_widget(
        Paragraph::new(lines).block(Block::default().borders(Borders::ALL).title(" Sessions ")),
        area,
    );
}

fn styled(text: &str, color: Color) -> ratatui::text::Span<'static> {
    ratatui::text::Span::styled(text.to_string(), Style::default().fg(color))
}
