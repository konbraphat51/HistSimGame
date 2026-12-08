//! Rendering of the Economy lab: mix, indicators, goods and groups tables, cause breakdown and event log.

use histsim_core::lab::allocation::{
    GOOD_COUNT, GROUP_COUNT, Good, PriceRegime, Report, Role, SolverKind,
};
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Cell, Paragraph, Row, Table, Wrap};

use super::AllocationLab;
use super::text::{event_text, good_name, regime_name, role_name, solver_name};
use crate::i18n::Lang;
use crate::widgets::{bar, labeled};

/// Height below which the compact layout is used.
const COMPACT_HEIGHT: u16 = 34;

/// Draws the whole lab into `area`.
pub fn draw(lab: &AllocationLab, frame: &mut Frame, area: Rect, lang: Lang) {
    let compact = area.height < COMPACT_HEIGHT;
    let heights = if compact { [4, 6, 8] } else { [8, 8, 10] };
    let [top, goods, groups, bottom] = Layout::vertical([
        Constraint::Length(heights[0]),
        Constraint::Length(heights[1]),
        Constraint::Length(heights[2]),
        Constraint::Min(1),
    ])
    .areas(area);
    if compact {
        draw_compact_top(lab, frame, top, lang);
    } else {
        let [mix, indicators] =
            Layout::horizontal([Constraint::Percentage(40), Constraint::Percentage(60)]).areas(top);
        draw_mix(
            lab,
            frame,
            mix,
            lang,
            panel(lang.pick("Allocation mix", "配分ミックス")),
        );
        draw_indicators(
            lab,
            frame,
            indicators,
            lang,
            panel(lang.pick("Indicators", "指標")),
        );
    }
    draw_goods(lab, frame, goods, lang, compact);
    draw_groups(lab, frame, groups, lang, compact);
    if compact {
        draw_log(lab, frame, bottom, lang, Block::new());
    } else {
        let [causes, log] =
            Layout::horizontal([Constraint::Percentage(45), Constraint::Percentage(55)])
                .areas(bottom);
        draw_causes(
            lab,
            frame,
            causes,
            lang,
            panel(lang.pick("Causes", "原因の内訳")),
        );
        draw_log(
            lab,
            frame,
            log,
            lang,
            panel(lang.pick("Event log", "出来事")),
        );
    }
}

fn panel(title: &'static str) -> Block<'static> {
    Block::bordered().title(title)
}

fn percent(value: f64) -> String {
    format!("{:.0}%", value * 100.0)
}

fn welfare_color(value: f64) -> Color {
    match value {
        v if v >= 0.85 => Color::Green,
        v if v >= 0.6 => Color::Yellow,
        _ => Color::Red,
    }
}

fn dim() -> Style {
    Style::new().fg(Color::DarkGray)
}

fn mode_key(kind: SolverKind) -> &'static str {
    match kind {
        SolverKind::Reciprocity => "1",
        SolverKind::Redistribution => "2",
        SolverKind::Market => "3",
    }
}

fn mix_lines(lab: &AllocationLab, lang: Lang, width: usize) -> Vec<Line<'static>> {
    let mix = lab.economy.mix();
    SolverKind::ALL
        .iter()
        .map(|&kind| {
            let selected = kind == lab.mode;
            let marker = if selected { "▶" } else { " " };
            let style = if selected {
                Style::new().add_modifier(Modifier::BOLD)
            } else {
                Style::new()
            };
            let label = format!("{marker}{} {}", mode_key(kind), solver_name(lang, kind));
            Line::from(vec![
                Span::styled(pad(&label, 18), style),
                bar(mix[kind.index()], width, Color::Cyan),
                Span::styled(format!(" {:>3}", percent(mix[kind.index()])), style),
            ])
        })
        .collect()
}

/// Pads `text` with spaces to `width` terminal cells.
fn pad(text: &str, width: usize) -> String {
    let used = unicode_width(text);
    format!("{text}{}", " ".repeat(width.saturating_sub(used)))
}

/// Cuts `text` to at most `width` terminal cells.
fn truncate(text: &str, width: usize) -> String {
    let mut used = 0;
    text.chars()
        .take_while(|&c| {
            used += unicode_width(c.encode_utf8(&mut [0; 4]));
            used <= width
        })
        .collect()
}

/// Approximate terminal width: CJK characters count double.
fn unicode_width(text: &str) -> usize {
    text.chars()
        .map(|c| if (c as u32) >= 0x1100 { 2 } else { 1 })
        .sum()
}

fn draw_mix(lab: &AllocationLab, frame: &mut Frame, area: Rect, lang: Lang, block: Block<'static>) {
    let width = (area.width as usize).saturating_sub(26).clamp(6, 24);
    let mut lines = mix_lines(lab, lang, width);
    lines.push(Line::styled(
        lang.pick(
            "Pick 1/2/3, then +/- (others rescale)",
            "1/2/3で選び +/- で調整（他は按分）",
        ),
        dim(),
    ));
    let report = lab.economy.report();
    let weights = &report.goods[lab.good].weights;
    lines.push(Line::styled(
        format!(
            "{}: {} {} / {} {} / {} {}",
            good_name(lang, lab.selected_good()),
            lang.pick("R", "互"),
            percent(weights[0]),
            lang.pick("D", "再"),
            percent(weights[1]),
            lang.pick("M", "市"),
            percent(weights[2]),
        ),
        dim(),
    ));
    frame.render_widget(Paragraph::new(lines).block(block), area);
}

fn fulfilment_line(label: String, value: Option<f64>, color: Color, width: usize) -> Line<'static> {
    match value {
        Some(v) => Line::from(vec![
            Span::styled(pad(&label, 20), dim()),
            bar((v / 1.3).min(1.0), width, color),
            Span::raw(format!(" {}", percent(v))),
        ]),
        None => Line::from(vec![Span::styled(pad(&label, 20), dim()), Span::raw("-")]),
    }
}

fn indicator_lines(lab: &AllocationLab, lang: Lang, width: usize) -> Vec<Line<'static>> {
    let r = lab.economy.report();
    let bar_line = |label: &str, value: f64, color: Color, extra: String| {
        Line::from(vec![
            Span::styled(pad(label, 20), dim()),
            bar(value, width, color),
            Span::raw(format!(" {extra}")),
        ])
    };
    vec![
        bar_line(
            lang.pick("Welfare (needs met)", "福祉（充足度）"),
            r.welfare_mean,
            welfare_color(r.welfare_mean),
            format!("{} min {}", percent(r.welfare_mean), percent(r.welfare_min)),
        ),
        bar_line(
            lang.pick("Gini consumption", "消費ジニ"),
            r.gini_consumption,
            Color::Magenta,
            format!("{:.2}", r.gini_consumption),
        ),
        bar_line(
            lang.pick("Gini wealth", "資産ジニ"),
            r.gini_wealth,
            Color::Magenta,
            format!("{:.2}", r.gini_wealth),
        ),
        bar_line(
            lang.pick("Shortage (Kornai)", "不足（コルナイ）"),
            (r.shortage_index * 3.0).min(1.0),
            Color::Red,
            format!(
                "{} {} {:.2}",
                percent(r.shortage_index),
                lang.pick("price idx", "物価"),
                r.price_index
            ),
        ),
        fulfilment_line(
            lang.pick("Plan: reported", "計画達成: 報告").to_string(),
            r.fulfilment_reported,
            Color::Yellow,
            width,
        ),
        fulfilment_line(
            lang.pick("Plan: true", "計画達成: 実際").to_string(),
            r.fulfilment_true,
            Color::Green,
            width,
        ),
        Line::styled(planner_text(lab, r, lang), dim()),
    ]
}

fn planner_text(lab: &AllocationLab, r: &Report, lang: Lang) -> String {
    match lang {
        Lang::En => format!(
            "Planner error σ {:.0}% ({} goods) | audit {} (attention {}) | N_c {:.0}",
            r.knowledge_sigma * 100.0,
            r.planned_goods,
            lab.economy.monitoring(),
            percent(r.attention_used),
            lab.economy.community_capacity()
        ),
        Lang::Ja => format!(
            "計画者の誤差 σ {:.0}%（{}財）| 監査 {}（注意 {}）| 監視容量 {:.0}",
            r.knowledge_sigma * 100.0,
            r.planned_goods,
            lab.economy.monitoring(),
            percent(r.attention_used),
            lab.economy.community_capacity()
        ),
    }
}

fn draw_indicators(
    lab: &AllocationLab,
    frame: &mut Frame,
    area: Rect,
    lang: Lang,
    block: Block<'static>,
) {
    let width = (area.width as usize).saturating_sub(42).clamp(6, 24);
    frame.render_widget(
        Paragraph::new(indicator_lines(lab, lang, width)).block(block),
        area,
    );
}

/// Four-line summary for small terminals: mix, welfare, shortage and plan gap.
fn draw_compact_top(lab: &AllocationLab, frame: &mut Frame, area: Rect, lang: Lang) {
    let r = lab.economy.report();
    let mix = lab.economy.mix();
    let mut mix_spans = vec![Span::styled(lang.pick("Mix ", "配分 "), dim())];
    for kind in SolverKind::ALL {
        let selected = kind == lab.mode;
        let style = if selected {
            Style::new().add_modifier(Modifier::REVERSED)
        } else {
            Style::new()
        };
        mix_spans.push(Span::styled(
            format!(
                "{}{} {} ",
                mode_key(kind),
                solver_name(lang, kind),
                percent(mix[kind.index()])
            ),
            style,
        ));
    }
    let gap = match (r.fulfilment_reported, r.fulfilment_true) {
        (Some(a), Some(b)) => format!(
            "{} {} / {} {}",
            lang.pick("plan reported", "計画報告"),
            percent(a),
            lang.pick("true", "実際"),
            percent(b)
        ),
        _ => lang.pick("no plan", "計画なし").to_string(),
    };
    let lines = vec![
        Line::from(mix_spans),
        Line::from(vec![
            Span::styled(lang.pick("Welfare ", "福祉 "), dim()),
            bar(r.welfare_mean, 8, welfare_color(r.welfare_mean)),
            Span::raw(format!(
                " {} {} {:.2}/{:.2}",
                percent(r.welfare_mean),
                lang.pick("gini c/w", "ジニ 消費/資産"),
                r.gini_consumption,
                r.gini_wealth
            )),
        ]),
        Line::from(vec![
            Span::styled(lang.pick("Shortage ", "不足 "), dim()),
            Span::raw(format!(
                "{} {} {:.2} | {}",
                percent(r.shortage_index),
                lang.pick("price idx", "物価"),
                r.price_index,
                gap
            )),
        ]),
        Line::styled(planner_text(lab, r, lang), dim()),
    ];
    frame.render_widget(Paragraph::new(lines), area);
}

fn header(cells: Vec<String>) -> Row<'static> {
    Row::new(cells.into_iter().map(Cell::from))
        .style(Style::new().add_modifier(Modifier::BOLD).fg(Color::Cyan))
}

fn draw_goods(lab: &AllocationLab, frame: &mut Frame, area: Rect, lang: Lang, compact: bool) {
    let head = header(
        [
            lang.pick("Good", "財"),
            lang.pick("R/D/M %", "互/再/市%"),
            lang.pick("Supply", "供給"),
            lang.pick("Demand", "需要"),
            lang.pick("Plan p", "公定価"),
            lang.pick("Market p", "市場価"),
            lang.pick("Queue", "行列"),
            lang.pick("Regime", "体制"),
            lang.pick("Quota", "割当"),
        ]
        .map(String::from)
        .to_vec(),
    );
    let rows: Vec<Row> = (0..GOOD_COUNT).map(|g| goods_row(lab, g, lang)).collect();
    let lengths: [u16; 9] = if compact {
        [10, 9, 6, 6, 6, 12, 9, 7, 5]
    } else {
        [14, 10, 7, 7, 8, 14, 12, 8, 6]
    };
    let widths = lengths.map(Constraint::Length);
    let block = if compact {
        Block::new()
    } else {
        panel(lang.pick("Goods (↑↓ select)", "財（↑↓で選択）"))
    };
    frame.render_widget(Table::new(rows, widths).header(head).block(block), area);
}

fn goods_row(lab: &AllocationLab, g: usize, lang: Lang) -> Row<'static> {
    let r = &lab.economy.report().goods[g];
    let state = lab.economy.state(Good::ALL[g]);
    let black = if state.regime == PriceRegime::Controlled && r.shadow_price > r.trade_price * 1.05
    {
        format!(" ({:.2})", r.shadow_price)
    } else {
        String::new()
    };
    let queue_style = match r.unfilled_share {
        s if s > 0.15 => Style::new().fg(Color::Red),
        s if s > 0.05 => Style::new().fg(Color::Yellow),
        _ => Style::new(),
    };
    let marker = if g == lab.good { "▶" } else { " " };
    let row = Row::new(vec![
        Cell::from(format!("{marker}{}", good_name(lang, Good::ALL[g]))),
        Cell::from(format!(
            "{:.0}/{:.0}/{:.0}",
            r.weights[0] * 100.0,
            r.weights[1] * 100.0,
            r.weights[2] * 100.0
        )),
        Cell::from(format!("{:.0}", r.supply)),
        Cell::from(format!("{:.0}", r.demand)),
        Cell::from(format!("{:.2}", state.plan_price)),
        Cell::from(format!("{:.2}{black}", r.trade_price)),
        Cell::from(format!("{:.0} {}", r.queue, percent(r.unfilled_share))).style(queue_style),
        Cell::from(regime_name(lang, state.regime)),
        Cell::from(percent(state.quota_rate)),
    ]);
    if g == lab.good {
        row.style(Style::new().add_modifier(Modifier::BOLD))
    } else {
        row
    }
}

fn draw_groups(lab: &AllocationLab, frame: &mut Frame, area: Rect, lang: Lang, compact: bool) {
    let wide = area.width >= 100;
    let mut head = vec![
        lang.pick("Group", "集団").to_string(),
        lang.pick("Tier", "階層").to_string(),
        lang.pick("Needs met", "充足度").to_string(),
        lang.pick("Income", "所得").to_string(),
        lang.pick("Wealth", "資産").to_string(),
        lang.pick("Consum.", "消費").to_string(),
        lang.pick("Arbitr.", "裁定益").to_string(),
    ];
    let mut widths = vec![
        Constraint::Length(17),
        Constraint::Length(5),
        Constraint::Length(17),
        Constraint::Length(7),
        Constraint::Length(7),
        Constraint::Length(8),
        Constraint::Length(8),
    ];
    if wide {
        for good in Good::ALL {
            head.push(good_name(lang, good).chars().take(4).collect());
            widths.push(Constraint::Length(6));
        }
    }
    let rows: Vec<Row> = (0..GROUP_COUNT)
        .map(|i| group_row(lab, i, lang, wide))
        .collect();
    let block = if compact {
        Block::new()
    } else {
        panel(lang.pick(
            "Groups (←→ select, p priority)",
            "集団（←→選択・p 優先階層）",
        ))
    };
    frame.render_widget(
        Table::new(rows, widths).header(header(head)).block(block),
        area,
    );
}

fn group_row(lab: &AllocationLab, i: usize, lang: Lang, wide: bool) -> Row<'static> {
    let spec = &lab.economy.groups()[i];
    let r = &lab.economy.report().groups[i];
    let marker = if i == lab.group { "▶" } else { " " };
    let name = format!("{marker}{}", role_name(lang, spec.role));
    let mut cells = vec![
        Cell::from(name),
        Cell::from(lab.economy.priority(i).to_string()),
        Cell::from(Line::from(vec![
            bar(r.welfare, 10, welfare_color(r.welfare)),
            Span::raw(format!(" {}", percent(r.welfare))),
        ])),
        Cell::from(format!("{:.2}", r.income)),
        Cell::from(format!("{:.1}", r.wealth)),
        Cell::from(format!("{:.2}", r.consumption)),
        Cell::from(if r.arbitrage > 0.005 {
            format!("{:.2}", r.arbitrage)
        } else {
            String::new()
        }),
    ];
    if wide {
        for g in 0..GOOD_COUNT {
            let needs = spec.need[g] > 0.0;
            cells.push(Cell::from(if needs {
                percent(r.met[g])
            } else {
                "-".into()
            }));
        }
    }
    let row = Row::new(cells);
    if i == lab.group {
        row.style(Style::new().add_modifier(Modifier::BOLD))
    } else {
        row
    }
}

fn draw_causes(
    lab: &AllocationLab,
    frame: &mut Frame,
    area: Rect,
    lang: Lang,
    block: Block<'static>,
) {
    let r = lab.economy.report();
    let losses = &r.losses;
    let rows = [
        (
            lang.pick("Free-riding (reciprocity)", "ただ乗り（互酬）"),
            losses.free_riding,
        ),
        (
            lang.pick("Leakage (corruption)", "漏出（腐敗）"),
            losses.leakage,
        ),
        (
            lang.pick("Planner mismatch", "計画の需給ずれ"),
            losses.mismatch,
        ),
        (
            lang.pick("Unaffordable (market)", "購買力不足（市場）"),
            losses.unaffordable,
        ),
        (
            lang.pick("Queued, unobtainable", "行列・入手不能"),
            losses.queued,
        ),
        (
            lang.pick("Diverted to resale", "転売への横流し"),
            losses.diverted,
        ),
    ];
    let peak = rows.iter().map(|(_, v)| *v).fold(1.0, f64::max);
    let width = (area.width as usize).saturating_sub(34).clamp(4, 16);
    let mut lines: Vec<Line> = rows
        .iter()
        .map(|(label, value)| {
            Line::from(vec![
                Span::styled(pad(label, 26), dim()),
                bar(value / peak, width, Color::Red),
                Span::raw(format!(" {value:.0}")),
            ])
        })
        .collect();
    lines.push(Line::raw(""));
    lines.extend(good_detail(lab, lang));
    frame.render_widget(
        Paragraph::new(lines).block(block).wrap(Wrap { trim: true }),
        area,
    );
}

/// Cause lines for the selected good: plan target, reported and true deliveries, hiding and diversion.
fn good_detail(lab: &AllocationLab, lang: Lang) -> Vec<Line<'static>> {
    let r = &lab.economy.report().goods[lab.good];
    let name = good_name(lang, lab.selected_good());
    let mut lines = vec![Line::styled(
        format!("{name}:"),
        Style::new().add_modifier(Modifier::BOLD),
    )];
    if r.plan_target > 0.0 {
        lines.push(labeled(
            lang.pick("plan target / reported / true", "計画目標 / 報告 / 実際"),
            format!(
                "{:.0} / {:.0} / {:.0}",
                r.plan_target, r.plan_reported, r.plan_true
            ),
        ));
        lines.push(labeled(
            lang.pick("producers hide capacity", "生産者の能力隠し"),
            percent(r.underreport),
        ));
    }
    if r.diverted > 0.0 {
        lines.push(labeled(
            lang.pick("diverted to resale", "転売へ横流し"),
            format!("{:.0}", r.diverted),
        ));
    }
    lines.push(labeled(
        lang.pick("trade / black-market price", "取引価格 / 闇価格"),
        format!("{:.2} / {:.2}", r.trade_price, r.shadow_price),
    ));
    lines
}

fn draw_log(lab: &AllocationLab, frame: &mut Frame, area: Rect, lang: Lang, block: Block<'static>) {
    let roles: Vec<Role> = lab.economy.groups().iter().map(|g| g.role).collect();
    let rows = block.inner(area).height as usize;
    let log = lab.economy.log();
    let start = log.len().saturating_sub(rows);
    let text_width = (block.inner(area).width as usize).saturating_sub(5);
    let lines: Vec<Line> = log[start..]
        .iter()
        .map(|event| {
            Line::from(vec![
                Span::styled(format!("t{:<3} ", event.tick), dim()),
                Span::raw(truncate(&event_text(lang, event, &roles), text_width)),
            ])
        })
        .collect();
    frame.render_widget(Paragraph::new(lines).block(block), area);
}
