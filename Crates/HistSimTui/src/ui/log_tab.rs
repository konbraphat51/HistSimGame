//! Log tab: recent events, newest first.

use histsim_core::world::World;
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::Line;
use ratatui::widgets::{Block, Paragraph, Wrap};

use super::format::format_date;
use crate::app::App;

/// Draws the log; events about the player's polity are bold.
pub fn draw(frame: &mut Frame, area: Rect, app: &App, world: &World) {
    let lines: Vec<Line> = world
        .log
        .iter()
        .rev()
        .skip(app.log_scroll)
        .map(|entry| {
            let style = if entry.polity == Some(world.player) {
                Style::new().add_modifier(Modifier::BOLD)
            } else {
                Style::new()
            };
            Line::styled(
                format!("{} {}", format_date(entry.year, entry.month), entry.text),
                style,
            )
        })
        .collect();
    frame.render_widget(
        Paragraph::new(lines)
            .wrap(Wrap { trim: true })
            .block(Block::bordered().title("Log (j/k scroll)")),
        area,
    );
}
