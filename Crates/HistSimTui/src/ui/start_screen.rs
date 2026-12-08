//! Start screen: choose the polity to play.

use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, List, ListItem, ListState, Paragraph, Wrap};

use super::format::polity_color;
use super::text;
use crate::app::App;

/// Draws the polity list with the lens description of the highlighted polity.
pub fn draw(frame: &mut Frame, area: Rect, app: &App) {
    let [body, help] = Layout::vertical([Constraint::Min(5), Constraint::Length(1)]).areas(area);
    let [list_area, detail_area] =
        Layout::horizontal([Constraint::Percentage(40), Constraint::Percentage(60)]).areas(body);
    let items: Vec<ListItem> = app
        .preview
        .polities
        .iter()
        .map(|polity| {
            ListItem::new(Line::from(vec![
                Span::styled("● ", Style::new().fg(polity_color(polity))),
                Span::raw(polity.name.clone()),
                Span::styled(
                    format!("  {}", polity.regime.active.name()),
                    Style::new().fg(Color::DarkGray),
                ),
            ]))
        })
        .collect();
    let mut state = ListState::default().with_selected(Some(app.start_index));
    frame.render_stateful_widget(
        List::new(items)
            .block(Block::bordered().title(text::TITLE))
            .highlight_style(Style::new().fg(Color::Yellow).bold())
            .highlight_symbol("> "),
        list_area,
        &mut state,
    );
    let polity = &app.preview.polities[app.start_index];
    let lens = polity.lens();
    let detail = vec![
        Line::styled(
            polity.name.clone(),
            Style::new().fg(polity_color(polity)).bold(),
        ),
        Line::raw(""),
        Line::raw(format!("Regime: {}", polity.regime.active.name())),
        Line::raw(format!("Agency currency: {}", lens.agency_name)),
        Line::raw(format!("Success means: {}", lens.success_metric)),
        Line::raw(format!("Laws: {}", lens.law_procedure)),
        Line::raw(""),
        Line::styled(lens.feel, Style::new().italic()),
    ];
    frame.render_widget(
        Paragraph::new(detail)
            .wrap(Wrap { trim: true })
            .block(Block::bordered().title("Choose your polity")),
        detail_area,
    );
    frame.render_widget(
        Paragraph::new(text::START_HELP).style(Style::new().fg(Color::DarkGray)),
        help,
    );
}
