//! Exchange tab: open channels of the player and the proposal form with gain estimates.

use histsim_core::exchange::{self, Channel, Protocol};
use histsim_core::world::World;
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, List, ListItem, ListState, Paragraph, Wrap};

use super::format::polity_color;
use crate::app::App;
use crate::exchange_form::{ExchangeForm, FormField};

/// Draws the channel list above the proposal form.
pub fn draw(frame: &mut Frame, area: Rect, app: &App, world: &World) {
    let [channels_area, form_area] =
        Layout::vertical([Constraint::Length(5), Constraint::Min(6)]).areas(area);
    draw_channels(frame, channels_area, app, world);
    draw_form(frame, form_area, app, world);
}

fn draw_channels(frame: &mut Frame, area: Rect, app: &App, world: &World) {
    let ids = app.player_channel_ids();
    let items: Vec<ListItem> = ids
        .iter()
        .filter_map(|id| world.channels.iter().find(|c| c.id == *id))
        .map(|channel| ListItem::new(channel_line(channel, world)))
        .collect();
    let mut state = ListState::default();
    if !items.is_empty() {
        state.select(Some(app.channel_index.min(items.len() - 1)));
    }
    let empty = items.is_empty();
    let list = List::new(items)
        .block(Block::bordered().title("Open channels (x closes)"))
        .highlight_style(Style::new().fg(Color::Yellow).bold())
        .highlight_symbol("> ");
    frame.render_stateful_widget(list, area, &mut state);
    if empty {
        let inner = area.inner(ratatui::layout::Margin::new(1, 1));
        frame.render_widget(
            Paragraph::new("No open channels").style(Style::new().fg(Color::DarkGray)),
            inner,
        );
    }
}

fn channel_line(channel: &Channel, world: &World) -> Line<'static> {
    let terms = &channel.terms;
    let partner = if channel.a == world.player {
        channel.b
    } else {
        channel.a
    };
    let partner = &world.polities[partner];
    let goods = if terms.protocol.is_two_way() {
        format!(
            "{} {:.0} <-> {} {:.0}",
            terms.a_gives.0.name(),
            terms.a_gives.1,
            terms.b_gives.0.name(),
            terms.b_gives.1
        )
    } else {
        format!("{} {:.0}", terms.a_gives.0.name(), terms.a_gives.1)
    };
    Line::from(vec![
        Span::styled(partner.name.clone(), Style::new().fg(polity_color(partner))),
        Span::raw(format!(
            " | {} | {goods} | {} mo",
            terms.protocol.name(),
            channel.months_left
        )),
    ])
}

fn draw_form(frame: &mut Frame, area: Rect, app: &App, world: &World) {
    let form = &app.form;
    let partner_id = form.partner(world);
    let partner = &world.polities[partner_id];
    let proposal = form.proposal(world);
    let mut lines = vec![
        field_line(
            form,
            FormField::Partner,
            "Partner",
            format!("< {} >  ({})", partner.name, partner.regime.active.name()),
        ),
        field_line(
            form,
            FormField::Protocol,
            "Protocol",
            format!("< {} >", form.protocol().name()),
        ),
        field_line(
            form,
            FormField::GiveGood,
            "You give",
            format!("< {} >", form.give_good().name()),
        ),
        field_line(
            form,
            FormField::GiveQuantity,
            "  per month",
            format!("< {:.0} >", form.give_quantity()),
        ),
    ];
    if form.protocol().is_two_way() {
        lines.push(field_line(
            form,
            FormField::GetGood,
            "You get",
            format!("< {} >", form.get_good().name()),
        ));
        lines.push(field_line(
            form,
            FormField::GetQuantity,
            "  per month",
            format!("< {:.0} >", form.get_quantity()),
        ));
    } else if form.protocol() == Protocol::Market {
        lines.push(Line::styled(
            "  paid in specie at the mean price",
            Style::new().fg(Color::DarkGray),
        ));
    } else {
        lines.push(Line::styled(
            "  one-way: nothing is returned",
            Style::new().fg(Color::DarkGray),
        ));
    }
    let (own_gain, _) = exchange::evaluate(world, &proposal);
    let (estimate, sigma) = exchange::estimate_partner_gain(world, &proposal);
    lines.push(Line::from(vec![
        Span::styled("Your gain: ", Style::new().fg(Color::Cyan)),
        Span::raw(format!("{own_gain:+.1}")),
        Span::styled("   Partner gain: ", Style::new().fg(Color::Cyan)),
        Span::raw(format!("≈{estimate:+.1} ± {sigma:.1}")),
    ]));
    lines.push(match &app.message {
        Some(message) if message.is_error => {
            Line::styled(message.text.clone(), Style::new().fg(Color::Red))
        }
        Some(message) => Line::styled(message.text.clone(), Style::new().fg(Color::Green)),
        None => Line::styled(
            "Tab: next field | Left/Right: change | Enter: propose",
            Style::new().fg(Color::DarkGray),
        ),
    });
    for protocol in Protocol::ALL {
        lines.push(protocol_line(protocol, world, partner_id));
    }
    frame.render_widget(
        Paragraph::new(lines)
            .wrap(Wrap { trim: false })
            .block(Block::bordered().title("Propose a channel")),
        area,
    );
}

fn field_line(form: &ExchangeForm, field: FormField, name: &str, value: String) -> Line<'static> {
    let focused = form.focus == field;
    let style = if focused {
        Style::new().fg(Color::Yellow).bold()
    } else {
        Style::new()
    };
    Line::from(vec![
        Span::raw(if focused { "> " } else { "  " }),
        Span::styled(format!("{name:<12}"), Style::new().fg(Color::Cyan)),
        Span::styled(value, style),
    ])
}

/// Marks a protocol with a check or the reason the player or the partner cannot speak it.
fn protocol_line(protocol: Protocol, world: &World, partner: usize) -> Line<'static> {
    let own = protocol.can_speak(&world.polities[world.player]);
    let theirs = protocol.can_speak(&world.polities[partner]);
    match (own, theirs) {
        (Ok(()), Ok(())) => Line::styled(
            format!("✓ {}", protocol.name()),
            Style::new().fg(Color::Green),
        ),
        (Err(reason), _) => Line::styled(
            format!("✗ {}: you - {reason}", protocol.name()),
            Style::new().fg(Color::DarkGray),
        ),
        (_, Err(reason)) => Line::styled(
            format!("✗ {}: partner - {reason}", protocol.name()),
            Style::new().fg(Color::DarkGray),
        ),
    }
}
