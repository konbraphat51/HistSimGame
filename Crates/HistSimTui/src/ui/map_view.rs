//! World map: real coastlines with each region as a point in its owner's color, plus fog of war.

use histsim_core::world::World;
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Color, Style};
use ratatui::symbols::Marker;
use ratatui::text::{Line, Span};
use ratatui::widgets::Block;
use ratatui::widgets::canvas::{Canvas, Map, MapResolution};

use super::format::{LensView, Precision, polity_color};
use crate::app::App;
use crate::fog;

/// Draws the map for the current viewport, hiding regions the player's lens cannot see.
pub fn draw(frame: &mut Frame, area: Rect, app: &App, world: &World) {
    let visible = fog::visible_regions(world);
    let fogged = visible.len() < world.regions.len();
    let view = app.view;
    let title = format!(
        "Map: {}{}",
        view.label(),
        if fogged { " (fog of war)" } else { "" }
    );
    let canvas = Canvas::default()
        .block(
            Block::bordered()
                .title(title)
                .title_bottom(selection_summary(app, world, &visible)),
        )
        .marker(Marker::Braille)
        .x_bounds(view.lon_bounds())
        .y_bounds(view.lat_bounds())
        .paint(|ctx| {
            ctx.draw(&Map {
                color: Color::DarkGray,
                resolution: MapResolution::High,
            });
            ctx.layer();
            // The selected region is drawn last so its label stays on top.
            let ordered = visible
                .iter()
                .filter(|i| **i != app.selected_region)
                .chain(visible.iter().filter(|i| **i == app.selected_region));
            for &index in ordered {
                let region = &world.regions[index];
                let color = polity_color(&world.polities[region.owner]);
                let selected = index == app.selected_region;
                let show_label = selected || view.shows_all_labels();
                let marker = if selected { "◉" } else { "●" };
                let mut spans = vec![Span::styled(marker, Style::new().fg(color).bold())];
                if show_label {
                    let style = if selected {
                        Style::new().fg(Color::Yellow).bold().reversed()
                    } else {
                        Style::new().fg(color)
                    };
                    spans.push(Span::styled(format!(" {}", region.name), style));
                }
                ctx.print(region.lon, region.lat, Line::from(spans));
            }
        });
    frame.render_widget(canvas, area);
}

/// One-line description of the selected region, seen through the player's lens.
fn selection_summary(app: &App, world: &World, visible: &[usize]) -> String {
    if !visible.contains(&app.selected_region) {
        return String::new();
    }
    let region = &world.regions[app.selected_region];
    let owner = &world.polities[region.owner];
    let view = LensView::of_player(world);
    let population = view.text(
        region.population,
        5.0,
        region.owner,
        100 + app.selected_region as u64,
        Precision::Whole,
    );
    format!(" {} | {} | pop {population} M ", region.name, owner.name)
}
