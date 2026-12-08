//! Small drawing helpers shared by labs.

use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span};

/// Renders a horizontal bar of `width` cells filled to `value` in [0, 1].
pub fn bar(value: f64, width: usize, color: Color) -> Span<'static> {
    let filled = ((value.clamp(0.0, 1.0)) * width as f64).round() as usize;
    let text = format!(
        "{}{}",
        "█".repeat(filled),
        "·".repeat(width.saturating_sub(filled))
    );
    Span::styled(text, Style::new().fg(color))
}

/// A "label: value" line with a dimmed label.
pub fn labeled(label: &str, value: String) -> Line<'static> {
    Line::from(vec![
        Span::styled(format!("{label}: "), Style::new().fg(Color::DarkGray)),
        Span::raw(value),
    ])
}
