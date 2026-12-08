//! End screen: the Era Ledger summarizing every polity at the end of the scenario.

use histsim_core::world::World;
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Style, Stylize};
use ratatui::text::Span;
use ratatui::widgets::{Block, Cell, Paragraph, Row, Table};

use super::format::polity_color;

/// Draws the final ledger with exact figures (the era is over, the veil is lifted).
pub fn draw(frame: &mut Frame, area: Rect, world: &World) {
    let [body, help] = Layout::vertical([Constraint::Min(5), Constraint::Length(1)]).areas(area);
    let rows: Vec<Row> = world
        .polities
        .iter()
        .enumerate()
        .map(|(id, polity)| {
            Row::new(vec![
                Cell::from(Span::styled(
                    polity.name.clone(),
                    Style::new().fg(polity_color(polity)).bold(),
                )),
                Cell::from(polity.regime.active.name()),
                Cell::from(format!("{:.1} M", world.population(id))),
                Cell::from(format!("{:.1}", polity.tech)),
                Cell::from(format!("{:.0}%", polity.stability * 100.0)),
            ])
        })
        .collect();
    let table = Table::new(
        rows,
        [
            Constraint::Length(20),
            Constraint::Length(22),
            Constraint::Length(12),
            Constraint::Length(8),
            Constraint::Length(10),
        ],
    )
    .header(Row::new(["Polity", "Final regime", "Population", "Tech", "Stability"]).bold())
    .block(Block::bordered().title(format!(
        "Era Ledger {}-{}",
        world.year - 1,
        world.end_year
    )));
    frame.render_widget(table, body);
    frame.render_widget(
        Paragraph::new("Enter / q to quit").style(Style::new().fg(Color::DarkGray)),
        help,
    );
}
