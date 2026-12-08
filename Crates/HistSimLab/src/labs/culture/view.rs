//! Drawing of the culture lab: pop table, distribution histogram, support gauges, cause breakdown and event log.

use histsim_core::lab::culture::{AXIS_COUNT, Axis, CultureLab};
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Cell, Paragraph, Row, Table, Wrap};

use super::text::{axis_name, axis_short, describe, event_color, pop_name};
use crate::i18n::Lang;
use crate::widgets::bar;

const SPARK: [char; 8] = ['▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];
/// Width from which the wide layout (value text in the table, breakdown column) is used.
const WIDE_WIDTH: u16 = 110;

/// Draws the whole lab into `area`.
pub fn draw(frame: &mut Frame, area: Rect, lab: &CultureLab, pop: usize, axis: usize, lang: Lang) {
    if area.width < 20 || area.height < 8 {
        return;
    }
    let wide = area.width >= WIDE_WIDTH;
    let log_height = if area.height >= 34 {
        area.height.saturating_sub(22).max(10)
    } else {
        3
    };
    let why_height = if area.height >= 28 { 3 } else { 2 };
    let [table, why, middle, log] = Layout::vertical([
        Constraint::Length(lab.pops.len() as u16 + 1),
        Constraint::Length(why_height),
        Constraint::Min(0),
        Constraint::Length(log_height),
    ])
    .areas(area);
    draw_table(frame, table, lab, pop, axis, lang, wide);
    draw_why(frame, why, lab, pop, axis, lang);
    draw_middle(frame, middle, lab, pop, axis, lang, wide);
    draw_log(frame, log, lab, lang);
}

fn selected_style(selected: bool) -> Style {
    if selected {
        Style::new()
            .bg(Color::DarkGray)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::new()
    }
}

fn percent(value: f64) -> String {
    format!("{:>3.0}", value * 100.0)
}

fn draw_table(
    frame: &mut Frame,
    area: Rect,
    lab: &CultureLab,
    pop_sel: usize,
    axis_sel: usize,
    lang: Lang,
    wide: bool,
) {
    let (name_w, bar_w, support_w): (u16, usize, usize) =
        if wide { (20, 8, 10) } else { (14, 7, 8) };
    let dial_w = if wide { bar_w + 3 } else { bar_w };
    let mut widths = vec![Constraint::Length(name_w)];
    widths.extend([Constraint::Length(dial_w as u16); AXIS_COUNT]);
    widths.extend([
        Constraint::Length(4),
        Constraint::Length(support_w as u16),
        Constraint::Length(support_w as u16),
    ]);

    let head_style = Style::new().fg(Color::DarkGray);
    let mut head = vec![Cell::from(Span::styled(
        lang.pick("Pop", "集団"),
        head_style,
    ))];
    for (i, axis) in Axis::ALL.iter().enumerate() {
        let style = if i == axis_sel {
            Style::new().fg(Color::Yellow).add_modifier(Modifier::BOLD)
        } else {
            head_style
        };
        head.push(Cell::from(Span::styled(axis_short(*axis, lang), style)));
    }
    head.push(Cell::from(Span::styled(
        lang.pick("Id", "帰属"),
        head_style,
    )));
    head.push(Cell::from(Span::styled(
        lang.pick("Reported", "報告"),
        head_style,
    )));
    head.push(Cell::from(Span::styled(
        lang.pick("True?", "真?"),
        head_style,
    )));

    let mut rows = vec![Row::new(head)];
    for (index, pop) in lab.pops.iter().enumerate() {
        let selected = index == pop_sel;
        let marker = if selected { "▶ " } else { "  " };
        let mut cells = vec![Cell::from(Span::styled(
            format!("{marker}{}", pop_name(pop, lang)),
            selected_style(selected),
        ))];
        for (a, dial) in pop.dials.iter().enumerate() {
            let color = if a == axis_sel {
                Color::Yellow
            } else {
                Color::Cyan
            };
            let mut spans = vec![bar(dial.mean, bar_w, color)];
            if wide {
                spans.push(Span::raw(format!(" {}", percent(dial.mean).trim_start())));
            }
            let style = if selected && a == axis_sel {
                Style::new().add_modifier(Modifier::REVERSED)
            } else {
                Style::new()
            };
            cells.push(Cell::from(Line::from(spans)).style(style));
        }
        cells.push(Cell::from(Span::raw(percent(pop.salience))));
        cells.push(Cell::from(reported_cell(
            pop.reported_support,
            pop.revealed,
            support_w,
        )));
        cells.push(Cell::from(estimate_cell(lab, index, support_w)));
        rows.push(Row::new(cells));
    }
    frame.render_widget(Table::new(rows, widths), area);
}

fn reported_cell(value: f64, revealed: bool, width: usize) -> Line<'static> {
    let mark = if revealed {
        Span::styled("!", Style::new().fg(Color::Red))
    } else {
        Span::raw(" ")
    };
    Line::from(vec![
        bar(value, width.saturating_sub(5), Color::Cyan),
        Span::raw(format!(" {}", percent(value))),
        mark,
    ])
}

fn estimate_cell(lab: &CultureLab, index: usize, width: usize) -> Line<'static> {
    let (value, surveyed) = lab.estimated_support(index);
    let color = if surveyed {
        Color::Green
    } else {
        Color::DarkGray
    };
    let mark = if surveyed { " " } else { "?" };
    Line::from(vec![
        bar(value, width.saturating_sub(5), color),
        Span::styled(format!(" {}{mark}", percent(value)), Style::new().fg(color)),
    ])
}

fn signed(value: f64) -> String {
    let text = format!("{:+.3}", value);
    text.replacen("0.", ".", 1)
}

fn draw_why(
    frame: &mut Frame,
    area: Rect,
    lab: &CultureLab,
    pop_index: usize,
    axis_index: usize,
    lang: Lang,
) {
    let pop = &lab.pops[pop_index];
    let axis = Axis::ALL[axis_index];
    let flow = &lab.flows[pop_index];
    let c = flow.contributions[axis_index];
    let r = flow.receptiveness;
    let who = format!("{}/{}", pop_name(pop, lang), axis_name(axis, lang));
    let causes = match lang {
        Lang::En => format!(
            "{who}: conf{} pres{} cont{} drift{} contact{} ={}",
            signed(c.conformist),
            signed(c.prestige),
            signed(c.content),
            signed(c.drift),
            signed(c.contact),
            signed(c.total())
        ),
        Lang::Ja => format!(
            "{who}: 同調{} 威信{} 内容{} 漂流{} 接触{} ={}",
            signed(c.conformist),
            signed(c.prestige),
            signed(c.content),
            signed(c.drift),
            signed(c.contact),
            signed(c.total())
        ),
    };
    let receptive = match lang {
        Lang::En => format!(
            "chi {:.2} = open {:.2} x identity {:.2} x distance {:.2} x elite {:.2} x2; contact = trade {:.1} x chi x {:.2} x gap",
            r.chi,
            r.openness,
            r.salience_factor,
            r.distance_factor,
            r.elite_factor,
            lab.trade_intensity(),
            lab.params.contact_rate
        ),
        Lang::Ja => format!(
            "chi {:.2} = 開放{:.2} x 帰属{:.2} x 距離{:.2} x エリート{:.2} x2; 接触 = 交易{:.1} x chi x {:.2} x 差",
            r.chi,
            r.openness,
            r.salience_factor,
            r.distance_factor,
            r.elite_factor,
            lab.trade_intensity(),
            lab.params.contact_rate
        ),
    };
    let lines = vec![
        Line::styled(causes, Style::new().fg(Color::White)),
        Line::styled(receptive, Style::new().fg(Color::DarkGray)),
    ];
    frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: true }), area);
}

fn draw_middle(
    frame: &mut Frame,
    area: Rect,
    lab: &CultureLab,
    pop: usize,
    axis: usize,
    lang: Lang,
    wide: bool,
) {
    let constraints: Vec<Constraint> = if wide {
        vec![
            Constraint::Percentage(36),
            Constraint::Percentage(34),
            Constraint::Percentage(30),
        ]
    } else {
        vec![Constraint::Length(area.width.min(42)), Constraint::Min(0)]
    };
    let areas = Layout::horizontal(constraints).split(area);
    draw_histogram(frame, areas[0], lab, pop, axis, lang);
    draw_gauges(frame, areas[1], lab, lang);
    if wide {
        draw_breakdown(frame, areas[2], lab, pop, lang);
    }
}

fn spark_line(density: &[f64]) -> String {
    let max = density.iter().cloned().fold(0.0, f64::max).max(1e-9);
    density
        .iter()
        .map(|d| SPARK[((d / max) * 7.0).round().clamp(0.0, 7.0) as usize])
        .collect()
}

fn marker_line(lab: &CultureLab, axis: Axis, bins: usize) -> Line<'static> {
    let place = |value: f64| ((value * bins as f64) as usize).min(bins.saturating_sub(1));
    let (foreign, ideal) = (
        place(lab.foreign_profile[axis.index()]),
        place(lab.regime_ideal[axis.index()]),
    );
    let spans: Vec<Span> = (0..bins)
        .map(|i| match i {
            _ if i == foreign => Span::styled("▲", Style::new().fg(Color::Magenta)),
            _ if i == ideal => Span::styled("◆", Style::new().fg(Color::Yellow)),
            _ => Span::raw(" "),
        })
        .collect();
    Line::from(spans)
}

fn draw_histogram(
    frame: &mut Frame,
    area: Rect,
    lab: &CultureLab,
    pop_index: usize,
    axis_index: usize,
    lang: Lang,
) {
    let axis = Axis::ALL[axis_index];
    let bins = (area.width as usize).saturating_sub(6).clamp(8, 36);
    let dial = lab.pops[pop_index].dials[axis_index];
    let dim = Style::new().fg(Color::DarkGray);
    let lines = vec![
        Line::from(vec![
            Span::styled(
                format!(
                    "{}{} ",
                    lang.pick("Distribution: ", "分布："),
                    axis_name(axis, lang)
                ),
                Style::new().add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                format!("◆{} ", lang.pick("regime", "体制")),
                Style::new().fg(Color::Yellow),
            ),
            Span::styled(
                format!("▲{}", lang.pick("foreign", "外国")),
                Style::new().fg(Color::Magenta),
            ),
        ]),
        Line::from(vec![
            Span::styled(lang.pick("pop  ", "集団 "), dim),
            Span::styled(
                spark_line(&lab.histogram(axis, bins, Some(pop_index))),
                Style::new().fg(Color::Yellow),
            ),
        ]),
        Line::from(vec![
            Span::styled(lang.pick("all  ", "全体 "), dim),
            Span::styled(
                spark_line(&lab.histogram(axis, bins, None)),
                Style::new().fg(Color::Cyan),
            ),
        ]),
        Line::from([vec![Span::raw("     ")], marker_line(lab, axis, bins).spans].concat()),
        Line::styled(
            format!(
                "{} {:.2}±{:.2}  ◆{:.2}  ▲{:.2}",
                lang.pick("mean", "平均"),
                dial.mean,
                dial.spread,
                lab.regime_ideal[axis_index],
                lab.foreign_profile[axis_index],
            ),
            dim,
        ),
    ];
    frame.render_widget(Paragraph::new(lines), area);
}

fn level_color(value: f64) -> Color {
    if value > 0.6 {
        Color::Green
    } else if value > 0.3 {
        Color::Yellow
    } else {
        Color::Red
    }
}

fn gauge_line(label: &str, value: f64, color: Color, note: String) -> Line<'static> {
    Line::from(vec![
        Span::styled(format!("{label}: "), Style::new().fg(Color::DarkGray)),
        bar(value, 8, color),
        Span::raw(format!(" {}%", percent(value).trim_start())),
        Span::styled(format!(" {note}"), Style::new().fg(Color::DarkGray)),
    ])
}

fn draw_gauges(frame: &mut Frame, area: Rect, lab: &CultureLab, lang: Lang) {
    let estimated = lab.weighted(|i, _| lab.estimated_support(i).0);
    let surveyed = lab.survey.as_ref();
    let true_note = match surveyed {
        Some(s) => match lang {
            Lang::En => format!("Y{} honest {:.0}%", s.taken_at, s.honesty * 100.0),
            Lang::Ja => format!("Y{} 正直{:.0}%", s.taken_at, s.honesty * 100.0),
        },
        None => lang.pick("est.=rep. [v]", "推定=報告[v]").to_string(),
    };
    let true_color = if surveyed.is_some() {
        Color::Green
    } else {
        Color::DarkGray
    };
    let c = &lab.controls;
    let on_off = |on: bool| lang.pick(if on { "ON" } else { "off" }, if on { "有" } else { "無" });
    let (controls, params) = match lang {
        Lang::En => (
            format!(
                "Prop {} Repr {}/5 Trade {}/10",
                on_off(c.propaganda),
                c.repression,
                c.trade
            ),
            format!(
                "Elite {} Shock {:.1} conf {:.2} pres {:.2}",
                on_off(c.elite_conversion),
                lab.shock_level,
                lab.params.conformity,
                lab.params.prestige
            ),
        ),
        Lang::Ja => (
            format!(
                "宣伝{} 弾圧{}/5 交易{}/10",
                on_off(c.propaganda),
                c.repression,
                c.trade
            ),
            format!(
                "転向{} ショック{:.1} 同調{:.2} 威信{:.2}",
                on_off(c.elite_conversion),
                lab.shock_level,
                lab.params.conformity,
                lab.params.prestige
            ),
        ),
    };
    let mut lines = vec![
        gauge_line(
            lang.pick("Reported", "報告支持"),
            lab.mean_reported(),
            Color::Cyan,
            format!(
                "{} {:.2}",
                lang.pick("falsif.", "偽装"),
                lab.falsification_pressure()
            ),
        ),
        gauge_line(
            lang.pick("True", "真の支持"),
            estimated,
            true_color,
            true_note,
        ),
        gauge_line(
            lang.pick("Credibility", "信頼性"),
            lab.credibility,
            level_color(lab.credibility),
            format!("{} {:.0}%", lang.pick("debt", "負債"), lab.debt() * 100.0),
        ),
        gauge_line(
            lang.pick("Dissent", "公然の不満"),
            lab.revealed_share(),
            Color::Red,
            format!("{} {:.2}", lang.pick("cost", "費用"), lab.speaking_cost()),
        ),
        Line::raw(controls),
        Line::raw(params),
    ];
    if lab.crisis {
        lines.insert(
            0,
            Line::styled(
                lang.pick("REGIME CRISIS", "体制危機"),
                Style::new().fg(Color::Red).add_modifier(Modifier::BOLD),
            ),
        );
    }
    frame.render_widget(Paragraph::new(lines), area);
}

fn draw_breakdown(frame: &mut Frame, area: Rect, lab: &CultureLab, pop_index: usize, lang: Lang) {
    let flow = &lab.flows[pop_index];
    let title = format!(
        "{}: {}",
        lang.pick("Yearly change of", "年間変化："),
        pop_name(&lab.pops[pop_index], lang)
    );
    let mut lines = vec![
        Line::styled(title, Style::new().add_modifier(Modifier::BOLD)),
        Line::styled(
            lang.pick(
                "conf  pres  cont drift ctact",
                "同調  威信  内容 漂流  接触",
            ),
            Style::new().fg(Color::DarkGray),
        ),
    ];
    for (a, axis) in Axis::ALL.iter().enumerate() {
        let c = flow.contributions[a];
        lines.push(Line::from(vec![
            Span::raw(format!(
                "{} {} {} {} {} ",
                signed(c.conformist),
                signed(c.prestige),
                signed(c.content),
                signed(c.drift),
                signed(c.contact)
            )),
            Span::styled(axis_short(*axis, lang), Style::new().fg(Color::Cyan)),
        ]));
    }
    frame.render_widget(Paragraph::new(lines), area);
}

fn draw_log(frame: &mut Frame, area: Rect, lab: &CultureLab, lang: Lang) {
    let mut lines = vec![Line::styled(
        format!(
            "{}  Y{}",
            lang.pick("Event log (newest first)", "出来事（新しい順）"),
            lab.year
        ),
        Style::new().add_modifier(Modifier::BOLD),
    )];
    for entry in lab.log.iter().rev().take(area.height as usize) {
        lines.push(Line::from(vec![
            Span::styled(
                format!("Y{:<3} ", entry.year),
                Style::new().fg(Color::DarkGray),
            ),
            Span::styled(
                describe(&entry.event, lab, lang),
                Style::new().fg(event_color(&entry.event)),
            ),
        ]));
    }
    frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: true }), area);
}
