//! Campaign view: the node line with armies, depots and supply radius, plus orders in transit and the commander's reasoning.

use histsim_core::lab::warfare::battle::{Side, SupplyState, Terrain};
use histsim_core::lab::warfare::campaign::{Campaign, NODE_COUNT};
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Wrap};

use super::battle_view::pad;
use super::text::{campaign_event, intent_name, reason_name, side_name, supply_name, terrain_name};
use super::{WarfareLab, heading};
use crate::i18n::Lang;

fn centered(text: &str, width: usize) -> String {
    let used = Span::raw(text.to_string()).width();
    let left = width.saturating_sub(used) / 2;
    format!(
        "{}{}{}",
        " ".repeat(left),
        text,
        " ".repeat(width.saturating_sub(used + left))
    )
}

fn terrain_glyph(terrain: Terrain) -> &'static str {
    match terrain {
        Terrain::Open => "·",
        Terrain::Hills => "▲",
        Terrain::River => "≈",
        Terrain::Forest => "♣",
    }
}

fn supply_cell(state: SupplyState) -> (&'static str, Color) {
    match state {
        SupplyState::Fed => ("█", Color::Green),
        SupplyState::Strained => ("▒", Color::Yellow),
        SupplyState::Starving => ("░", Color::Red),
    }
}

/// Draws the campaign view.
pub fn draw(lab: &WarfareLab, frame: &mut Frame, area: Rect, lang: Lang) {
    let campaign = &lab.campaign;
    let cell = (area.width as usize / NODE_COUNT).clamp(3, 8);
    let compact = area.height < 30;
    let mut lines = map_lines(campaign, cell, lang);
    lines.extend(order_lines(lab, compact, lang));
    lines.extend(army_lines(campaign, compact, lang));
    lines.extend(event_lines(campaign, compact, lang));
    frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), area);
}

fn map_lines(campaign: &Campaign, cell: usize, lang: Lang) -> Vec<Line<'static>> {
    let mut lines = vec![heading(format!(
        "{} {} | {}",
        lang.pick("Day", "日"),
        campaign.day,
        lang.pick(
            "supply rows (Blue, Red): █ fed ▒ strained ░ none",
            "補給行(青,赤):█充足 ▒逼迫 ░なし"
        )
    ))];
    let nodes: Vec<usize> = (0..NODE_COUNT).collect();
    lines.push(Line::from(
        nodes
            .iter()
            .map(|n| {
                Span::styled(
                    centered(&n.to_string(), cell),
                    Style::new().fg(Color::DarkGray),
                )
            })
            .collect::<Vec<_>>(),
    ));
    lines.push(Line::from(
        nodes
            .iter()
            .map(|n| Span::raw(centered(terrain_glyph(campaign.nodes[*n]), cell)))
            .collect::<Vec<_>>(),
    ));
    lines.push(Line::from(
        nodes
            .iter()
            .map(|n| {
                let depot = campaign.depots.iter().find(|d| d.node == *n);
                match depot {
                    Some(d) => Span::styled(
                        centered("DEPOT", cell),
                        Style::new()
                            .fg(side_color(d.owner))
                            .add_modifier(Modifier::BOLD),
                    ),
                    None => Span::raw(" ".repeat(cell)),
                }
            })
            .collect::<Vec<_>>(),
    ));
    for side in Side::BOTH {
        lines.push(Line::from(
            nodes
                .iter()
                .map(|n| {
                    let (glyph, color) = supply_cell(campaign.supply_at(side, *n));
                    Span::styled(
                        glyph.repeat(cell.saturating_sub(1)) + " ",
                        Style::new().fg(color),
                    )
                })
                .collect::<Vec<_>>(),
        ));
    }
    lines.push(Line::from(
        nodes
            .iter()
            .map(|n| army_cell(campaign, *n, cell))
            .collect::<Vec<_>>(),
    ));
    lines
}

fn side_color(side: Side) -> Color {
    match side {
        Side::A => Color::LightBlue,
        Side::B => Color::LightRed,
    }
}

fn army_cell(campaign: &Campaign, node: usize, cell: usize) -> Span<'static> {
    let a = campaign.armies[0].node == node;
    let b = campaign.armies[1].node == node;
    let (text, color) = match (a, b) {
        (true, true) => ("A×B", Color::Yellow),
        (true, false) => ("A", side_color(Side::A)),
        (false, true) => ("B", side_color(Side::B)),
        _ => ("", Color::Reset),
    };
    Span::styled(
        centered(text, cell),
        Style::new().fg(color).add_modifier(Modifier::BOLD),
    )
}

fn order_lines(lab: &WarfareLab, compact: bool, lang: Lang) -> Vec<Line<'static>> {
    let campaign = &lab.campaign;
    let delay = campaign.order_delay_to(campaign.armies[0].node);
    let draft = lab.draft;
    let threshold = if draft.kind.uses_threshold() {
        format!(" (x{:.1})", draft.threshold)
    } else {
        String::new()
    };
    let mut lines = vec![
        heading(
            lang.pick("Orders and command delay", "命令と指揮の遅れ")
                .to_string(),
        ),
        Line::from(format!(
            "{} {}{}  -> {} {} {}{}",
            lang.pick("Draft:", "草案:"),
            intent_name(draft.kind, lang),
            threshold,
            lang.pick("reaches the army in", "軍に届くまで"),
            delay,
            lang.pick("days", "日"),
            if compact { "" } else { "  [i, ←→, Enter]" }
        )),
    ];
    match (campaign.held_intent, campaign.held_issued_day) {
        (Some(intent), Some(issued)) => lines.push(Line::from(format!(
            "{} {} ({} {}, {} {} {})",
            lang.pick("Commander holds:", "司令官の手元の命令:"),
            intent_name(intent.kind, lang),
            lang.pick("issued day", "発出日"),
            issued,
            lang.pick("age", "経過"),
            campaign.day.saturating_sub(issued),
            lang.pick("days", "日")
        ))),
        _ => lines.push(Line::from(
            lang.pick(
                "Commander holds: no order yet",
                "司令官の手元の命令:まだなし",
            )
            .to_string(),
        )),
    }
    for order in &campaign.pending {
        lines.push(Line::from(Span::styled(
            format!(
                "  {} {} — {} {} ({} {} {})",
                lang.pick("in transit:", "伝達中:"),
                intent_name(order.intent.kind, lang),
                lang.pick("arrives day", "到着日"),
                order.arrives_day,
                lang.pick("ETA", "あと"),
                order.arrives_day.saturating_sub(campaign.day),
                lang.pick("days", "日")
            ),
            Style::new().fg(Color::Yellow),
        )));
    }
    lines
}

fn army_lines(campaign: &Campaign, compact: bool, lang: Lang) -> Vec<Line<'static>> {
    let mut lines = vec![section(
        compact,
        lang.pick("Armies and what each commander knows", "両軍と司令官の把握"),
    )];
    for side in Side::BOTH {
        let army = &campaign.armies[side.index()];
        let fraction = campaign.supply_fraction(side, army.node);
        lines.push(Line::from(vec![
            Span::styled(
                pad(side_name(side, lang), 11),
                Style::new()
                    .fg(side_color(side))
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw(format!(
                "{} {} | {} {:>5.0} | {} {:.2} | {} {} {:.0}%{}",
                lang.pick("node", "地点"),
                army.node,
                lang.pick("men", "兵"),
                army.size,
                lang.pick("cohesion", "凝集力"),
                army.cohesion,
                lang.pick("supply", "補給"),
                supply_name(army.supply, lang),
                fraction * 100.0,
                if compact {
                    String::new()
                } else {
                    format!(
                        " | {} {:.2} | {} {:.1} | {}",
                        lang.pick("fatigue", "疲労"),
                        army.fatigue,
                        lang.pick("fort", "陣地"),
                        army.fortification,
                        terrain_name(campaign.nodes[army.node], lang)
                    )
                },
            )),
        ]));
    }
    match campaign.report {
        Some(report) => lines.push(Line::from(format!(
            "{} {}, ~{:.0} {}, {} {} {}",
            lang.pick("Enemy report: seen at node", "敵情報:目撃地点"),
            report.node,
            report.estimated_size,
            lang.pick("men (estimate)", "人(推定)"),
            lang.pick("age", "経過"),
            report.age_days,
            lang.pick("days", "日")
        ))),
        None => lines.push(Line::from(
            lang.pick(
                "Enemy report: none (no sighting yet)",
                "敵情報:なし(未確認)",
            )
            .to_string(),
        )),
    }
    lines.push(Line::from(format!(
        "{} {}",
        lang.pick("Your commander:", "自軍司令官:"),
        reason_name(campaign.last_decision.reason, lang)
    )));
    lines.push(Line::from(format!(
        "{} {}",
        lang.pick("Red commander:", "赤軍司令官:"),
        reason_name(campaign.enemy_decision.reason, lang)
    )));
    if campaign.battle_pending {
        lines.push(Line::from(Span::styled(
            lang.pick("CONTACT: press b to fight the battle", "接敵:b で戦闘")
                .to_string(),
            Style::new().fg(Color::Yellow).add_modifier(Modifier::BOLD),
        )));
    }
    lines
}

fn event_lines(campaign: &Campaign, compact: bool, lang: Lang) -> Vec<Line<'static>> {
    let mut lines = vec![section(compact, lang.pick("Log", "記録"))];
    let skip = campaign
        .events
        .len()
        .saturating_sub(if compact { 3 } else { 6 });
    for event in campaign.events.iter().skip(skip) {
        lines.push(Line::from(format!(
            "{} {}: {}",
            lang.pick("day", "日"),
            event.day,
            campaign_event(event.kind, lang)
        )));
    }
    lines
}

/// A section heading; in compact layouts a dimmed rule to save rows.
fn section(compact: bool, title: &str) -> Line<'static> {
    if compact {
        Line::from(Span::styled(
            format!("— {title} —"),
            Style::new().fg(Color::Cyan),
        ))
    } else {
        heading(title.to_string())
    }
}
