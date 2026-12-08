//! Top-level rendering: chooses the screen, lays out the main screen and draws its bars.

pub mod actions_tab;
pub mod end_screen;
pub mod exchange_tab;
pub mod format;
pub mod log_tab;
pub mod map_view;
pub mod overlay;
pub mod overview_tab;
pub mod start_screen;
pub mod text;
pub mod world_tab;

use histsim_core::world::World;
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Paragraph, Tabs};

use crate::app::{App, Screen, Tab};
use format::{LensView, Precision, format_date, polity_color};

/// Draws the whole application for the current frame.
pub fn draw(frame: &mut Frame, app: &App) {
    match (app.screen, app.world()) {
        (Screen::Start, _) | (_, None) => start_screen::draw(frame, frame.area(), app),
        (Screen::Playing, Some(world)) => {
            draw_main(frame, app, world);
            overlay::draw(frame, app, world);
        }
        (Screen::Ended, Some(world)) => end_screen::draw(frame, frame.area(), world),
    }
}

fn draw_main(frame: &mut Frame, app: &App, world: &World) {
    let [top, middle, bottom, help] = Layout::vertical([
        Constraint::Length(4),
        Constraint::Min(8),
        Constraint::Length(5),
        Constraint::Length(1),
    ])
    .areas(frame.area());
    draw_top_bar(frame, top, app, world);
    let [map_area, panel_area] =
        Layout::horizontal([Constraint::Percentage(40), Constraint::Percentage(60)]).areas(middle);
    map_view::draw(frame, map_area, app, world);
    draw_panel(frame, panel_area, app, world);
    draw_recent_log(frame, bottom, world);
    frame.render_widget(
        Paragraph::new(text::HELP_LINE).style(Style::new().fg(Color::DarkGray)),
        help,
    );
}

fn draw_top_bar(frame: &mut Frame, area: Rect, app: &App, world: &World) {
    let player = &world.polities[world.player];
    let view = LensView::of_player(world);
    let lens = player.lens();
    let clock = if app.paused {
        Span::styled("PAUSED", Style::new().fg(Color::Yellow).bold())
    } else {
        Span::styled("RUNNING", Style::new().fg(Color::Green).bold())
    };
    let stability = view.text(player.stability, 0.5, world.player, 50, Precision::Percent);
    let first = Line::from(vec![
        Span::styled(format_date(world.year, world.month), Style::new().bold()),
        Span::raw("  "),
        clock,
        Span::raw(format!("  (speed {}/5)", app.speed)),
        Span::raw("  "),
        Span::styled(
            player.name.clone(),
            Style::new().fg(polity_color(player)).bold(),
        ),
    ]);
    let second = Line::from(vec![
        Span::styled(
            player.regime.active.name(),
            Style::new().add_modifier(Modifier::BOLD),
        ),
        Span::raw(format!(
            "  |  {}: {:.0}  |  Stability: {stability}",
            lens.agency_name, player.agency
        )),
    ]);
    frame.render_widget(
        Paragraph::new(vec![first, second]).block(Block::bordered().title(text::TITLE)),
        area,
    );
}

fn draw_panel(frame: &mut Frame, area: Rect, app: &App, world: &World) {
    let [tabs_area, body] =
        Layout::vertical([Constraint::Length(1), Constraint::Min(3)]).areas(area);
    frame.render_widget(
        Tabs::new(text::TAB_TITLES)
            .select(app.tab.index())
            .highlight_style(Style::new().fg(Color::Yellow).bold())
            .divider(" "),
        tabs_area,
    );
    match app.tab {
        Tab::Overview => overview_tab::draw(frame, body, world),
        Tab::Actions => actions_tab::draw(frame, body, app, world),
        Tab::Exchange => exchange_tab::draw(frame, body, app, world),
        Tab::World => world_tab::draw(frame, body, world),
        Tab::Log => log_tab::draw(frame, body, app, world),
    }
}

fn draw_recent_log(frame: &mut Frame, area: Rect, world: &World) {
    let lines: Vec<Line> = world
        .log
        .iter()
        .rev()
        .take(3)
        .rev()
        .map(|entry| {
            Line::from(format!(
                "{} {}",
                format_date(entry.year, entry.month),
                entry.text
            ))
        })
        .collect();
    frame.render_widget(
        Paragraph::new(lines).block(Block::bordered().title("Recent events")),
        area,
    );
}
