//! Main screen of the colony lab: colony list, what home knows (and optionally the truth), and the message queue.

use histsim_core::lab::colony::physics::{delivery_year, home_control_share};
use histsim_core::lab::colony::{
    Colony, ColonyWorld, EventRecord, OrderKind, OrderOutcome, SITES, Status,
};
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Paragraph, Wrap};

use super::text::{
    change_text, clause_name, clause_value, event_kind_name, format_span, governance_class,
    order_name, outcome_name, resolution_text, site_name, status_label,
};
use super::{ColonyLab, Notice};
use crate::i18n::Lang;
use crate::widgets::bar;
use histsim_core::lab::colony::{ClauseRow, OrderError};

/// Draws the main screen into `area`.
pub fn draw(lab: &ColonyLab, frame: &mut Frame, area: Rect, lang: Lang) {
    if area.height < 8 || area.width < 40 {
        frame.render_widget(Paragraph::new(header_line(lab, lang)), area);
        return;
    }
    let queue_height = if area.height >= 34 { 10 } else { 5 };
    let [header, notice, body, queue] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Min(4),
        Constraint::Length(queue_height),
    ])
    .areas(area);
    frame.render_widget(Paragraph::new(header_line(lab, lang)), header);
    frame.render_widget(Paragraph::new(notice_line(lab.notice, lang)), notice);
    let list_width = if area.width >= 100 { 40 } else { 31 };
    let [list, detail] =
        Layout::horizontal([Constraint::Length(list_width), Constraint::Min(10)]).areas(body);
    draw_list(lab, frame, list, lang);
    draw_detail(lab, frame, detail, lang);
    draw_queue(lab, frame, queue, lang);
}

/// Top line: clock, pending order type and draft ship speed.
pub fn header_line(lab: &ColonyLab, lang: Lang) -> Line<'static> {
    let order = order_name(OrderKind::ALL[lab.order_index], lang);
    let mut spans = vec![
        Span::styled(
            format!(" {} {:.0} ", lang.pick("Year", "年"), lab.world.year),
            Style::new().fg(Color::Black).bg(Color::Yellow),
        ),
        Span::raw(format!(
            "  {} [←→]: {order}   {} {:.2}c",
            lang.pick("Order", "命令"),
            lang.pick("draft ship", "建設船速"),
            lab.world.draft_beta
        )),
    ];
    if lab.god_view {
        spans.push(Span::styled(
            lang.pick("   GOD VIEW", "   神の視点"),
            Style::new().fg(Color::Magenta).add_modifier(Modifier::BOLD),
        ));
    }
    Line::from(spans)
}

/// Feedback line for the last action.
pub fn notice_line(notice: Notice, lang: Lang) -> Line<'static> {
    let text = match notice {
        Notice::None => String::new(),
        Notice::Founded { site, landfall } => format!(
            "{} {}: {} {landfall:.1}",
            lang.pick("Ship sent to", "出航:"),
            site_name(&SITES[site], lang),
            lang.pick("expected landfall", "着陸予定")
        ),
        Notice::AlreadyFounded => lang
            .pick("That site is already founded", "その地はすでに建設済み")
            .to_string(),
        Notice::OrderSent { site, kind, arrive } => format!(
            "{} {}: {} {arrive:.1}",
            site_name(&SITES[site], lang),
            order_name(kind, lang),
            lang.pick("will arrive", "到着予定")
        ),
        Notice::OrderBlocked(OrderError::NoLandfallNews) => lang
            .pick(
                "Home has no landfall news yet: cannot address orders",
                "着陸の報せがまだ無く、命令を宛てられない",
            )
            .to_string(),
        Notice::OrderBlocked(OrderError::KnownIndependent) => lang
            .pick(
                "Home knows the colony is independent: no authority",
                "独立が判明済みで命令権がない",
            )
            .to_string(),
    };
    Line::styled(format!(" {text}"), Style::new().fg(Color::Cyan))
}

/// Formats a distance as light-minutes for in-system sites and light years otherwise.
fn format_distance(distance_ly: f64, lang: Lang) -> String {
    if distance_ly < 0.01 {
        let minutes = distance_ly * 525_960.0;
        format!("{minutes:.0} {}", lang.pick("light-min", "光分"))
    } else {
        format!("{distance_ly:.2} {}", lang.pick("ly", "光年"))
    }
}

/// What home believes about the colony's state in one line.
fn belief_line(world: &ColonyWorld, colony: &Colony, lang: Lang) -> String {
    match colony.status {
        Status::Unfounded => lang.pick("not founded", "未建設").to_string(),
        _ if colony.known.independence.is_some() => {
            lang.pick("independent (heard)", "独立（既報）").to_string()
        }
        _ if !colony.known.landed => match colony.status {
            Status::InTransit { landfall, .. } => match lang {
                Lang::En => format!("ship under way, expected {landfall:.0}"),
                Lang::Ja => format!("航行中・着陸予定 {landfall:.0}"),
            },
            _ => lang.pick("landfall unconfirmed", "着陸未確認").to_string(),
        },
        _ => match colony.known.as_of {
            Some(as_of) => match lang {
                Lang::En => format!("news as of {as_of:.0} ({:.0} y old)", world.year - as_of),
                Lang::Ja => format!("{as_of:.0}年時点の報せ（{:.0}年前）", world.year - as_of),
            },
            None => lang
                .pick("landed, no report yet", "着陸済み・報告待ち")
                .to_string(),
        },
    }
}

fn draw_list(lab: &ColonyLab, frame: &mut Frame, area: Rect, lang: Lang) {
    let mut lines: Vec<Line> = Vec::new();
    for (index, colony) in lab.world.colonies.iter().enumerate() {
        let marker = if index == lab.selected { "▶" } else { " " };
        let style = if index == lab.selected {
            Style::new().fg(Color::Yellow).add_modifier(Modifier::BOLD)
        } else {
            Style::new()
        };
        lines.push(Line::styled(
            format!("{marker} {}", site_name(&colony.site, lang)),
            style,
        ));
        lines.push(Line::styled(
            format!(
                "    {} · {} {}",
                format_distance(colony.site.distance_ly, lang),
                lang.pick("lag", "遅延"),
                format_span(colony.lag_years())
            ),
            Style::new().fg(Color::DarkGray),
        ));
        let mut second = format!("    {}", belief_line(&lab.world, colony, lang));
        if lab.god_view
            && matches!(colony.status, Status::Independent { .. })
            && colony.known.independence.is_none()
        {
            second.push_str(lang.pick(" [truly independent]", " [実は独立]"));
        }
        lines.push(Line::styled(second, Style::new().fg(Color::Gray)));
    }
    let title = lang.pick(" Colonies ", " 植民地 ");
    frame.render_widget(
        Paragraph::new(lines).block(Block::bordered().title(title)),
        area,
    );
}

fn unrest_color(value: f64) -> Color {
    if value < 0.35 {
        Color::Green
    } else if value < 0.6 {
        Color::Yellow
    } else {
        Color::Red
    }
}

fn charter_summary(colony: &Colony, lang: Lang) -> Vec<Line<'static>> {
    let charter = &colony.original_charter;
    let parts: Vec<String> = ClauseRow::ALL
        .iter()
        .map(|row| {
            format!(
                "{}: {}",
                clause_name(*row, lang),
                clause_value(charter, *row, lang)
            )
        })
        .collect();
    vec![
        Line::styled(parts[..4].join(" | "), Style::new().fg(Color::DarkGray)),
        Line::styled(parts[4..].join(" | "), Style::new().fg(Color::DarkGray)),
    ]
}

fn known_lines(lab: &ColonyLab, colony: &Colony, lang: Lang) -> Vec<Line<'static>> {
    let known = &colony.known;
    let lag = colony.lag_years();
    let mut lines = Vec::new();
    if !lab.god_view {
        lines.push(Line::from(format!(
            "{}: {:.0}% · {}",
            lang.pick("Home control share", "本国の統制力"),
            home_control_share(lag) * 100.0,
            governance_class(lag, lang)
        )));
    }
    lines.push(Line::from(format!(
        "{}: {}",
        lang.pick("Home's picture", "本国の認識"),
        belief_line(&lab.world, colony, lang)
    )));
    if known.as_of.is_some() {
        if !lab.god_view {
            lines.push(Line::from(format!(
                "{}: {:.0}k  {}: {:.2}  {}: {:.1}",
                lang.pick("Population", "人口"),
                known.population_k,
                lang.pick("Economy", "経済"),
                known.economy,
                lang.pick("Credit received", "受領した貢納"),
                known.credit_total
            )));
        }
        lines.push(Line::from(vec![
            Span::raw(format!(
                "{}: ",
                lang.pick("Reported unrest", "報告された不満")
            )),
            bar(known.unrest, 14, unrest_color(known.unrest)),
            Span::raw(format!(" {:.2}", known.unrest)),
        ]));
    }
    lines
}

fn event_line(event: &EventRecord, lang: Lang, unaware: bool) -> Line<'static> {
    let tag = if unaware {
        lang.pick(" (home unaware)", "（本国は未把握）")
    } else {
        ""
    };
    Line::styled(
        format!(
            "  {:.0} {}: {}{tag}",
            event.year,
            event_kind_name(event.kind, lang),
            resolution_text(event.resolution, lang)
        ),
        Style::new().fg(if unaware { Color::Magenta } else { Color::Gray }),
    )
}

fn god_lines(lab: &ColonyLab, colony: &Colony, lang: Lang) -> Vec<Line<'static>> {
    let drift = &colony.drift;
    let rigidity = colony.charter.rigidity_breakdown();
    let threshold = colony.charter.exit.secession_threshold();
    let mut lines = vec![
        Line::styled(
            lang.pick("-- true state now --", "-- 現在の真の状態 --"),
            Style::new().fg(Color::Magenta).add_modifier(Modifier::BOLD),
        ),
        Line::from(format!(
            "{}: {:.0}k  {}: {:.2}  {}: {:.1}",
            lang.pick("Population", "人口"),
            colony.population_k,
            lang.pick("Economy", "経済"),
            colony.economy,
            lang.pick("Credit earned", "生じた貢納"),
            colony.credit_total
        )),
        Line::from(vec![
            Span::raw(format!(
                "{}: ",
                lang.pick("Identity divergence", "独自性の乖離")
            )),
            bar(colony.identity, 10, Color::Cyan),
            Span::raw(format!(" {:.2}", colony.identity)),
        ]),
        Line::from(vec![
            Span::raw(format!("{}: ", lang.pick("Autonomy demand", "自治要求"))),
            bar(
                colony.autonomy_demand,
                10,
                unrest_color(colony.autonomy_demand),
            ),
            Span::raw(format!(
                " {:.2} ({} {:.2}, {}/5)",
                colony.autonomy_demand,
                lang.pick("exit at", "離脱閾値"),
                threshold,
                colony.years_over_threshold
            )),
        ]),
        Line::from(format!(
            "{} {:.2} = {} {:.2} + {} {:.2} + {} {:.2} + {} {:.2} + {} {:.2} + {} {:.2}",
            lang.pick("drift target", "漂流の目標"),
            drift.target,
            lang.pick("lag", "遅延"),
            drift.lag,
            lang.pick("identity", "独自性"),
            drift.identity,
            lang.pick("remit", "上納"),
            drift.remittance,
            lang.pick("rigid", "硬直"),
            drift.rigidity,
            lang.pick("trade", "交易"),
            drift.trade,
            lang.pick("factions", "派閥"),
            drift.factions
        )),
    ];
    for event in colony.events.iter().rev().take(2).rev() {
        let known_at = delivery_year(event.year, colony.lag_years());
        lines.push(event_line(event, lang, known_at > lab.world.year));
    }
    lines.push(Line::styled(
        format!(
            "{} {:.2}: {} {:.2} {} {:.2} {} {:.2} {} {:.2} {} {:.2}",
            lang.pick("rigidity", "硬直度"),
            rigidity.total(),
            lang.pick("legis", "立法"),
            rigidity.legislature,
            lang.pick("emerg", "非常"),
            rigidity.emergency,
            lang.pick("amend", "改正"),
            rigidity.amendment,
            lang.pick("gov", "総督"),
            rigidity.governor,
            lang.pick("exit", "離脱"),
            rigidity.exit
        ),
        Style::new().fg(Color::DarkGray),
    ));
    lines
}

fn voyage_lines(lab: &ColonyLab, index: usize, lang: Lang) -> Vec<Line<'static>> {
    let quote = lab.world.quote_to(index, lab.world.draft_beta, 0.0);
    let landfall = lab.world.year + quote.earth_years;
    let news = landfall + SITES[index].distance_ly;
    vec![
        Line::from(lang.pick(
            "Not founded. c: edit charter, n: found with the current draft.",
            "未建設。c: 憲章を編集、n: 現在の草案で建設。",
        )),
        Line::from(format!(
            "{} {:.2}c (γ {:.4}): {} {} / {} {}",
            lang.pick("Voyage at", "航行速度"),
            quote.beta,
            quote.gamma,
            lang.pick("Earth-time", "地球時間"),
            format_span(quote.earth_years),
            lang.pick("ship-time", "船内時間"),
            format_span(quote.ship_years)
        )),
        Line::from(format!(
            "{} {landfall:.1}; {} {news:.1}",
            lang.pick("Landfall", "着陸"),
            lang.pick("home hears of it", "本国が知るのは")
        )),
    ]
}

fn draw_detail(lab: &ColonyLab, frame: &mut Frame, area: Rect, lang: Lang) {
    let colony = &lab.world.colonies[lab.selected];
    let mut lines = vec![Line::styled(
        format!(
            "{} — {}{}",
            site_name(&colony.site, lang),
            format_distance(colony.site.distance_ly, lang),
            if lab.god_view {
                format!(" [{}]", status_label(&colony.status, lang))
            } else {
                String::new()
            }
        ),
        Style::new().add_modifier(Modifier::BOLD),
    )];
    match colony.status {
        Status::Unfounded => lines.extend(voyage_lines(lab, lab.selected, lang)),
        _ => {
            lines.extend(known_lines(lab, colony, lang));
            if lab.god_view {
                lines.extend(god_lines(lab, colony, lang));
            } else {
                lines.push(Line::styled(
                    lang.pick("Events heard of:", "届いた出来事:"),
                    Style::new().fg(Color::DarkGray),
                ));
                for event in &colony.known.recent_events
                    [colony.known.recent_events.len().saturating_sub(3)..]
                {
                    lines.push(event_line(event, lang, false));
                }
                lines.extend(charter_summary(colony, lang));
            }
        }
    }
    let title = lang.pick(" What home knows ", " 本国が把握していること ");
    frame.render_widget(
        Paragraph::new(lines)
            .wrap(Wrap { trim: true })
            .block(Block::bordered().title(title)),
        area,
    );
}

fn order_lines(lab: &ColonyLab, lang: Lang) -> Vec<Line<'static>> {
    let mut flying = Vec::new();
    let mut arrived = Vec::new();
    for colony in &lab.world.colonies {
        let name = site_name(&colony.site, lang);
        for order in &colony.orders {
            let kind = order_name(order.kind, lang);
            if !order.arrived {
                flying.push((
                    order.arrive,
                    Line::styled(
                        format!(
                            "→ {name}: {kind}, {} {:.0}, ETA {:.1} ({} {})",
                            lang.pick("issued", "発令"),
                            order.issued,
                            order.arrive,
                            lang.pick("in", "あと"),
                            format_span(order.arrive - lab.world.year)
                        ),
                        Style::new().fg(Color::Yellow),
                    ),
                ));
                continue;
            }
            let learned = delivery_year(order.arrive, colony.lag_years());
            if learned > lab.world.year && !lab.god_view {
                arrived.push((
                    order.arrive,
                    Line::styled(
                        format!(
                            "? {name}: {kind} {} {:.1}; {} {learned:.1}",
                            lang.pick("arrived", "到着"),
                            order.arrive,
                            lang.pick("home learns the result at", "結果が本国に届くのは")
                        ),
                        Style::new().fg(Color::DarkGray),
                    ),
                ));
                continue;
            }
            let outcome = match (order.outcome, order.deferred_until) {
                (Some(outcome), _) => outcome_name(outcome, lang).to_string(),
                (None, Some(until)) => {
                    format!("{} {until:.0}", outcome_name(OrderOutcome::Deferred, lang))
                }
                (None, None) => String::new(),
            };
            let changes = if order.changes.is_empty() {
                lang.pick("unchanged", "変化なし").to_string()
            } else {
                order
                    .changes
                    .iter()
                    .map(|c| change_text(c, lang))
                    .collect::<Vec<_>>()
                    .join("; ")
            };
            arrived.push((
                order.arrive,
                Line::styled(
                    format!(
                        "✓ {name}: {kind} {} {:.0} → {} {:.1}: {outcome}. {}: {changes}",
                        lang.pick("issued", "発令"),
                        order.issued,
                        lang.pick("arrived", "到着"),
                        order.arrive,
                        lang.pick("situation", "状況")
                    ),
                    Style::new().fg(Color::Green),
                ),
            ));
        }
    }
    flying.sort_by(|a, b| a.0.total_cmp(&b.0));
    arrived.sort_by(|a, b| b.0.total_cmp(&a.0));
    flying
        .into_iter()
        .chain(arrived)
        .map(|(_, line)| line)
        .collect()
}

fn news_lines(lab: &ColonyLab, lang: Lang) -> Vec<Line<'static>> {
    let mut news: Vec<_> = lab.world.news.iter().collect();
    news.sort_by(|a, b| a.arrive.total_cmp(&b.arrive));
    news.iter()
        .take(3)
        .map(|item| {
            Line::styled(
                format!(
                    "← {}: {} {:.0}, {} {:.1}",
                    site_name(&SITES[item.colony], lang),
                    lang.pick("dispatch of", "発信"),
                    item.as_of,
                    lang.pick("arrives", "到着"),
                    item.arrive
                ),
                Style::new().fg(Color::Magenta),
            )
        })
        .collect()
}

fn draw_queue(lab: &ColonyLab, frame: &mut Frame, area: Rect, lang: Lang) {
    let mut lines = order_lines(lab, lang);
    if lines.is_empty() {
        lines.push(Line::styled(
            lang.pick(
                "No orders sent. Select a colony and press o (←→ changes the order type).",
                "命令なし。植民地を選び o で送信（←→で種別変更）。",
            ),
            Style::new().fg(Color::DarkGray),
        ));
    }
    if lab.god_view {
        lines.extend(news_lines(lab, lang));
    }
    let title = lang.pick(" Message queue and orders ", " 通信キューと命令 ");
    frame.render_widget(
        Paragraph::new(lines)
            .wrap(Wrap { trim: true })
            .block(Block::bordered().title(title)),
        area,
    );
}
