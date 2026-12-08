//! Actions tab: lens verbs and law verbs with their agency costs.

use histsim_core::verb::Verb;
use histsim_core::world::World;
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, List, ListItem, ListState, Paragraph, Wrap};

use crate::app::App;

/// Draws the list of available actions and the last action's result.
pub fn draw(frame: &mut Frame, area: Rect, app: &App, world: &World) {
    let player = &world.polities[world.player];
    let archetype = player.regime.active;
    let agency_name = player.lens().agency_name;
    let items: Vec<ListItem> = app
        .available_actions()
        .into_iter()
        .map(|verb| {
            let cost = verb.cost(archetype);
            let affordable = player.agency >= cost;
            let tag = if is_law(verb) { "Law " } else { "Lens" };
            let current = if is_current_law(verb, player) {
                " (current)"
            } else {
                ""
            };
            let style = if affordable {
                Style::new()
            } else {
                Style::new().fg(Color::DarkGray)
            };
            ListItem::new(Line::from(vec![
                Span::styled(format!("[{tag}] "), Style::new().fg(Color::Cyan)),
                Span::styled(format!("{cost:>3} "), Style::new().fg(Color::Yellow)),
                Span::styled(format!("{}{current}", verb.label()), style),
            ]))
        })
        .collect();
    let [list_area, message_area] =
        Layout::vertical([Constraint::Min(3), Constraint::Length(3)]).areas(area);
    let mut state = ListState::default().with_selected(Some(app.action_index));
    frame.render_stateful_widget(
        List::new(items)
            .block(
                Block::bordered().title(format!("Actions ({}: {:.0})", agency_name, player.agency)),
            )
            .highlight_style(Style::new().fg(Color::Yellow).bold())
            .highlight_symbol("> "),
        list_area,
        &mut state,
    );
    let (text, color) = match &app.message {
        Some(message) if message.is_error => (message.text.as_str(), Color::Red),
        Some(message) => (message.text.as_str(), Color::Green),
        None => ("Enter performs the highlighted action", Color::DarkGray),
    };
    frame.render_widget(
        Paragraph::new(text)
            .style(Style::new().fg(color))
            .wrap(Wrap { trim: true })
            .block(Block::bordered()),
        message_area,
    );
}

fn is_law(verb: Verb) -> bool {
    matches!(verb, Verb::EnactEconomicOrder(_) | Verb::SetTradePolicy(_))
}

fn is_current_law(verb: Verb, polity: &histsim_core::world::Polity) -> bool {
    match verb {
        Verb::EnactEconomicOrder(order) => polity.laws.economic_order == order,
        Verb::SetTradePolicy(policy) => polity.laws.trade_policy == policy,
        _ => false,
    }
}
