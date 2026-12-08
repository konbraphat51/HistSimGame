//! World tab: every polity's regime, population and stability as seen through the player's lens.

use histsim_core::world::World;
use ratatui::Frame;
use ratatui::layout::{Constraint, Rect};
use ratatui::style::{Style, Stylize};
use ratatui::text::Span;
use ratatui::widgets::{Block, Cell, Row, Table};

use super::format::{LensView, Precision, polity_color};

/// Draws the table of polities; foreign figures are blurred by the player's information capacity.
pub fn draw(frame: &mut Frame, area: Rect, world: &World) {
    let view = LensView::of_player(world);
    let rows: Vec<Row> = world
        .polities
        .iter()
        .enumerate()
        .map(|(id, polity)| {
            let ties = world
                .channels
                .iter()
                .filter(|c| {
                    (c.a == id && c.b == world.player) || (c.b == id && c.a == world.player)
                })
                .count();
            let name_style = Style::new().fg(polity_color(polity));
            let name = if id == world.player {
                Span::styled(format!("{} *", polity.name), name_style.bold())
            } else {
                Span::styled(polity.name.clone(), name_style)
            };
            Row::new(vec![
                Cell::from(name),
                Cell::from(polity.regime.active.name()),
                Cell::from(view.text(world.population(id), 10.0, id, 30, Precision::Whole)),
                Cell::from(view.text(polity.stability, 0.5, id, 50, Precision::Percent)),
                Cell::from(if id == world.player {
                    "-".to_string()
                } else {
                    ties.to_string()
                }),
            ])
        })
        .collect();
    let table = Table::new(
        rows,
        [
            Constraint::Length(18),
            Constraint::Length(20),
            Constraint::Length(12),
            Constraint::Length(16),
            Constraint::Length(5),
        ],
    )
    .header(Row::new(["Polity", "Regime", "Pop (M)", "Stability", "Ties"]).bold())
    .block(Block::bordered().title("World (figures as your regime sees them)"));
    frame.render_widget(table, area);
}
