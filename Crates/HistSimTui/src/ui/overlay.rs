//! Modal dialogs drawn over the main screen: the new-lens notice and the help overlay.

use histsim_core::world::World;
use ratatui::Frame;
use ratatui::layout::{Constraint, Flex, Layout, Rect};
use ratatui::style::{Color, Style};
use ratatui::text::Line;
use ratatui::widgets::{Block, Clear, Paragraph, Wrap};

use super::text;
use crate::app::{App, Modal};

/// Draws the open modal or help overlay, if any.
pub fn draw(frame: &mut Frame, app: &App, world: &World) {
    if let Some(Modal::NewLens(archetype)) = app.modal {
        let lens = world.polities[world.player].lens();
        let lines = vec![
            Line::styled(
                format!("A new lens is active: {}", archetype.name()),
                Style::new().fg(Color::Yellow).bold(),
            ),
            Line::raw(""),
            Line::raw(lens.feel),
            Line::raw(format!("Agency is now measured in {}.", lens.agency_name)),
            Line::raw(""),
            Line::styled("Enter to continue", Style::new().fg(Color::DarkGray)),
        ];
        show_dialog(frame, "The regime has changed", lines, 60, 10);
    } else if app.show_help {
        let lines = text::HELP_LINES.iter().map(|l| Line::raw(*l)).collect();
        show_dialog(frame, "Help (any key to close)", lines, 74, 18);
    }
}

fn show_dialog(frame: &mut Frame, title: &str, lines: Vec<Line>, width: u16, height: u16) {
    let area = centered(frame.area(), width, height);
    frame.render_widget(Clear, area);
    frame.render_widget(
        Paragraph::new(lines)
            .wrap(Wrap { trim: true })
            .block(Block::bordered().title(title.to_string())),
        area,
    );
}

fn centered(area: Rect, width: u16, height: u16) -> Rect {
    let [vertical] = Layout::vertical([Constraint::Length(height.min(area.height))])
        .flex(Flex::Center)
        .areas(area);
    let [rect] = Layout::horizontal([Constraint::Length(width.min(area.width))])
        .flex(Flex::Center)
        .areas(vertical);
    rect
}
