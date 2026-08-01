use ratatui::{
    Frame,
    layout::Rect,
    style::{Color, Style},
    text::Line,
    widgets::{Block, Borders, Paragraph},
};

use crate::engine::Metrics;
use crate::stats::report::sparkline;

pub fn render(frame: &mut Frame, area: Rect, metrics: &Metrics) {
    let line = Line::from(format!(
        " WPM {:.1}  ·  RAW {:.1}  ·  ACC {:.1}%  ·  ERR {}  ·  CONS {:.0}%  ·  {}",
        metrics.net_wpm,
        metrics.raw_wpm,
        metrics.accuracy,
        metrics.errors_uncorrected,
        metrics.consistency,
        metrics
            .wpm_samples
            .iter()
            .map(|value| ['▁', '▂', '▃', '▄', '▅', '▆', '▇', '█']
                [((*value / 120.0) * 7.0).clamp(0.0, 7.0) as usize])
            .collect::<String>()
    ));
    frame.render_widget(
        Paragraph::new(line)
            .style(Style::default().fg(Color::Cyan))
            .block(Block::default().borders(Borders::ALL)),
        area,
    );
    let _ = sparkline;
}
