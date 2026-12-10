//! Drawing of the System Encounter lab: system capsules, class-matrix cell, protocol list, flow breakdown and event log.

use histsim_core::lab::encounter::{
    ALLOC_PARTS, Availability, SIDES, Side, alloc_part_name, band_text, contamination_delta,
};
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph};
use unicode_width::UnicodeWidthChar;

use super::describe::{
    access_text, availability_code, availability_reason, build_error_text, describe_event,
    gateway_name, protocol_name, side_label,
};
use super::{EncounterLab, Notice};
use crate::i18n::Lang;
use crate::widgets::bar;

const DIM: Style = Style::new().fg(Color::DarkGray);
const SIDE_COLORS: [Color; SIDES] = [Color::Cyan, Color::Magenta];
const SPARK: [char; 8] = ['▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];

fn text_width(text: &str) -> usize {
    text.chars().map(|c| c.width().unwrap_or(0)).sum()
}

/// Cuts `text` to at most `width` display cells.
fn fit(text: &str, width: usize) -> String {
    let mut out = String::new();
    let mut used = 0;
    for c in text.chars() {
        let w = c.width().unwrap_or(0);
        if used + w > width {
            break;
        }
        out.push(c);
        used += w;
    }
    out
}

/// Cuts and right-pads `text` to exactly `width` display cells.
fn pad(text: &str, width: usize) -> String {
    let cut = fit(text, width);
    let blank = width.saturating_sub(text_width(&cut));
    cut + &" ".repeat(blank)
}

/// Splits `text` into at most `max_lines` lines of at most `width` cells, breaking at spaces where possible.
fn wrap(text: &str, width: usize, max_lines: usize) -> Vec<String> {
    let width = width.max(8);
    let mut lines: Vec<String> = Vec::new();
    let mut current = String::new();
    let mut used = 0;
    let mut last_space: Option<usize> = None;
    for c in text.chars() {
        let w = c.width().unwrap_or(0);
        if used + w > width {
            if let (Some(pos), true) = (last_space, c != ' ') {
                let rest = current.split_off(pos);
                lines.push(current.trim_end().to_string());
                current = rest.trim_start().to_string();
            } else {
                lines.push(std::mem::take(&mut current));
            }
            used = text_width(&current);
            last_space = None;
        }
        if c == ' ' {
            if current.is_empty() {
                continue;
            }
            last_space = Some(current.len());
        }
        current.push(c);
        used += w;
    }
    lines.push(current);
    lines.truncate(max_lines);
    lines
}

/// Draws a sparkline of the last `width` samples, scaled to their own range (at least 0.2 wide).
fn sparkline(values: &[f64], width: usize) -> String {
    if values.is_empty() || width == 0 {
        return String::new();
    }
    let start = values.len().saturating_sub(width);
    let shown = &values[start..];
    let lo = shown.iter().copied().fold(f64::INFINITY, f64::min);
    let hi = shown.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let span = (hi - lo).max(0.2);
    shown
        .iter()
        .map(|v| {
            let level = (((v - lo) / span) * 7.0).round().clamp(0.0, 7.0) as usize;
            SPARK[level]
        })
        .collect()
}

fn block(title: String, style: Style) -> Block<'static> {
    Block::default()
        .borders(Borders::ALL)
        .border_style(style)
        .title(Span::styled(
            format!(" {title} "),
            style.add_modifier(Modifier::BOLD),
        ))
}

fn status_color(state: Availability) -> Color {
    match state {
        Availability::Open => Color::Green,
        Availability::Makeshift => Color::Yellow,
        Availability::TrustTooLow { .. } => Color::LightYellow,
        _ => Color::Red,
    }
}

fn lines_to_paragraph(lines: Vec<Line<'static>>) -> Paragraph<'static> {
    Paragraph::new(lines)
}

/// Draws the whole lab into `area`.
pub fn draw(frame: &mut Frame, area: Rect, lab: &EncounterLab, lang: Lang) {
    if area.width < 60 || area.height < 16 {
        frame.render_widget(
            Paragraph::new(lang.pick("Terminal too small.", "端末が小さすぎます。")),
            area,
        );
        return;
    }
    let wide = area.width >= 100;
    let tall = area.height >= 34;
    let capsule_height = if tall { 12 } else { 7 };
    let matrix_height = if tall { 5 } else { 4 };
    let [capsules, matrix, bottom] = Layout::vertical([
        Constraint::Length(capsule_height),
        Constraint::Length(matrix_height),
        Constraint::Min(0),
    ])
    .areas(area);
    let [left_capsule, right_capsule] =
        Layout::horizontal([Constraint::Percentage(50), Constraint::Percentage(50)])
            .areas(capsules);
    draw_capsule(frame, left_capsule, lab, 0, lang, tall);
    draw_capsule(frame, right_capsule, lab, 1, lang, tall);
    draw_matrix(frame, matrix, lab, lang, tall);

    let list_width = if wide { 50 } else { 38 };
    let [list, right] =
        Layout::horizontal([Constraint::Length(list_width), Constraint::Min(0)]).areas(bottom);
    draw_protocols(frame, list, lab, lang);
    if tall {
        let [selected, why, log] = Layout::vertical([
            Constraint::Length(8),
            Constraint::Length(8),
            Constraint::Min(0),
        ])
        .areas(right);
        draw_selected(frame, selected, lab, lang);
        draw_why(frame, why, lab, lang);
        draw_log(frame, log, lab, lang);
    } else {
        let [combined, log] =
            Layout::vertical([Constraint::Length(7), Constraint::Min(0)]).areas(right);
        draw_combined(frame, combined, lab, lang);
        draw_log(frame, log, lab, lang);
    }
}

// ---- capsules --------------------------------------------------------------------------------

fn band_gauge(side: &Side) -> Vec<Span<'static>> {
    let spec = side.archetype.spec();
    (0..=8u8)
        .map(|b| {
            if b == side.band {
                Span::styled("█", Style::new().fg(Color::White))
            } else if (spec.band_min..=spec.band_max).contains(&b) {
                Span::styled("▒", Style::new().fg(Color::Gray))
            } else {
                Span::styled("·", DIM)
            }
        })
        .collect()
}

fn alloc_line(side: &Side, lang: Lang, bar_width: usize) -> Line<'static> {
    let colors = [Color::Green, Color::Yellow, Color::Cyan];
    let marks = [
        lang.pick("Rec", "互酬"),
        lang.pick("Red", "再分"),
        lang.pick("Mkt", "市場"),
    ];
    let mut spans = Vec::new();
    for part in 0..ALLOC_PARTS {
        spans.push(Span::styled(format!("{} ", marks[part]), DIM));
        spans.push(bar(side.alloc[part], bar_width, colors[part]));
        let value = if bar_width <= 1 {
            format!(" {:.2} ", side.alloc[part]).replace("0.", ".")
        } else {
            format!(" {:.2}  ", side.alloc[part])
        };
        spans.push(Span::raw(value));
    }
    Line::from(spans)
}

fn draw_capsule(
    frame: &mut Frame,
    area: Rect,
    lab: &EncounterLab,
    index: usize,
    lang: Lang,
    tall: bool,
) {
    let sim = &lab.sim;
    let side = sim.side(index);
    let spec = side.archetype.spec();
    let japanese = lang == Lang::Ja;
    let focused = lab.focus == index;
    let color = SIDE_COLORS[index];
    let style = if focused { Style::new().fg(color) } else { DIM };
    let title = format!(
        "{} {}{} · {} {}",
        side_label(index),
        if focused { "▶ " } else { "" },
        spec.name.get(japanese),
        spec.class.letter(),
        spec.class.valuation().get(japanese),
    );
    let inner_width = usize::from(area.width.saturating_sub(2));
    let frame_block = block(title, style);
    let inner = frame_block.inner(area);
    frame.render_widget(frame_block, area);

    let mut lines: Vec<Line<'static>> = Vec::new();
    let mut band_line = vec![Span::styled(
        format!("C{} ", side.band),
        Style::new().fg(color).add_modifier(Modifier::BOLD),
    )];
    band_line.extend(band_gauge(side));
    band_line.push(Span::styled(
        format!(" [C{}-C{}] ", spec.band_min, spec.band_max),
        DIM,
    ));
    if tall {
        band_line.push(Span::raw(fit(
            band_text(side.band).get(japanese),
            inner_width.saturating_sub(24),
        )));
    } else {
        let used: usize = band_line.iter().map(Span::width).sum();
        band_line.push(Span::styled(
            sparkline(&side.market_history, inner_width.saturating_sub(used)),
            Style::new().fg(color),
        ));
    }
    lines.push(Line::from(band_line));

    let role = spec.role.get(japanese);
    let dilemma = format!("{} [{}]", spec.dilemma.get(japanese), spec.stock);
    let trade = format!(
        "{} ⇄ {}",
        spec.offers.get(japanese),
        spec.wants.get(japanese)
    );
    if tall {
        for (marker, text) in [
            ("▸ ", role),
            ("⚖ ", dilemma.as_str()),
            ("⇄ ", trade.as_str()),
        ] {
            let wrapped = wrap(text, inner_width.saturating_sub(3), 2);
            let count = wrapped.len();
            for (i, w) in wrapped.into_iter().enumerate() {
                let prefix = if i == 0 { marker } else { "  " };
                lines.push(Line::from(vec![Span::styled(prefix, DIM), Span::raw(w)]));
            }
            if count == 1 {
                lines.push(Line::raw(""));
            }
        }
        lines.push(alloc_line(side, lang, 5));
        let spark_width = inner_width.saturating_sub(30);
        lines.push(Line::from(vec![
            Span::styled(format!("{} ", lang.pick("market share", "市場の割合")), DIM),
            Span::styled(
                sparkline(&side.market_history, spark_width),
                Style::new().fg(color),
            ),
            Span::raw(format!(
                " {:.2}→{:.2}  Δ{:.0}%",
                side.market_history.first().copied().unwrap_or(0.0),
                side.alloc[2],
                side.drift() * 100.0
            )),
        ]));
        let gateways = if side.gateways.is_empty() {
            "-".to_string()
        } else {
            side.gateways
                .iter()
                .map(|g| gateway_name(*g, lang))
                .collect::<Vec<_>>()
                .join(", ")
        };
        lines.push(Line::from(vec![
            Span::styled(format!("{} ", lang.pick("treasury", "財政")), DIM),
            bar(side.fiscal, 6, Color::Yellow),
            Span::raw(format!(" {:.2}  ", side.fiscal)),
            Span::styled(format!("{} ", lang.pick("dependency", "依存")), DIM),
            bar(side.dependency, 6, Color::Red),
            Span::raw(format!(" {:.2}  ", side.dependency)),
            Span::styled(format!("{} ", lang.pick("gateways", "GW")), DIM),
            Span::raw(fit(&gateways, inner_width.saturating_sub(50))),
        ]));
    } else {
        for (marker, text) in [
            ("▸ ", role),
            ("⚖ ", dilemma.as_str()),
            ("⇄ ", trade.as_str()),
        ] {
            lines.push(Line::from(vec![
                Span::styled(marker, DIM),
                Span::raw(fit(text, inner_width.saturating_sub(3))),
            ]));
        }
        let alloc = alloc_line(side, lang, 1).spans;
        lines.push(Line::from(alloc));
    }
    frame.render_widget(lines_to_paragraph(lines), inner);
}

// ---- class-matrix cell -----------------------------------------------------------------------

fn draw_matrix(frame: &mut Frame, area: Rect, lab: &EncounterLab, lang: Lang, tall: bool) {
    let sim = &lab.sim;
    let japanese = lang == Lang::Ja;
    let [a, b] = sim.classes();
    let title = format!(
        "{} × {}  {}",
        a.letter(),
        b.letter(),
        lang.pick(
            "class matrix (default · gateway · failure)",
            "クラスマトリクス（既定 · ゲートウェイ · 失敗）"
        )
    );
    let frame_block = block(title, Style::new().fg(Color::Yellow));
    let inner = frame_block.inner(area);
    frame.render_widget(frame_block, area);
    let width = usize::from(inner.width);
    let Some(cell) = sim.cell() else {
        frame.render_widget(
            Paragraph::new(lang.pick(
                "Not designed: two systems that must be decoded have no player locus.",
                "設計しない: 解読すべき体制同士にはプレイヤーの座がない。",
            )),
            inner,
        );
        return;
    };
    let default_name = protocol_name(cell.default, lang);
    let default_text = cell.default_text.get(japanese);
    let default_line = if default_name
        .to_lowercase()
        .starts_with(&default_text.to_lowercase())
    {
        default_name.to_string()
    } else {
        format!("{default_text} → {default_name}")
    };
    let gateway_text = cell.gateway_text.get(japanese);
    let failure = cell.failure.name.get(japanese);
    let hazard = sim.hazard_of(cell.default);
    let built = if sim.has_pair_gateway() {
        lang.pick(" (built)", "（設置済）")
    } else {
        ""
    };
    let lines: Vec<Line<'static>> = if tall {
        let hazard_text = hazard.map_or(String::new(), |h| {
            format!(
                "  {} {:.1}%/{}",
                lang.pick("hazard if run now", "今開けばハザード"),
                h.rate * 100.0,
                lang.pick("yr", "年")
            )
        });
        vec![
            Line::from(vec![
                Span::styled(lang.pick("default  ", "既定     "), DIM),
                Span::styled(
                    fit(&default_line, width.saturating_sub(9)),
                    Style::new().add_modifier(Modifier::BOLD),
                ),
            ]),
            Line::from(vec![
                Span::styled(lang.pick("gateway  ", "GW       "), DIM),
                Span::raw(fit(
                    &format!("{gateway_text}{built}"),
                    width.saturating_sub(9),
                )),
            ]),
            Line::from(vec![
                Span::styled(lang.pick("failure  ", "失敗     "), DIM),
                Span::styled(
                    fit(&format!("{failure}{hazard_text}"), width.saturating_sub(9)),
                    Style::new().fg(Color::Red),
                ),
            ]),
        ]
    } else {
        let hazard_text = hazard.map_or(String::new(), |h| {
            format!("  {:.1}%/{}", h.rate * 100.0, lang.pick("yr", "年"))
        });
        vec![
            Line::from(vec![
                Span::styled(
                    format!("{} ", cell.default_text.get(japanese)),
                    Style::new().add_modifier(Modifier::BOLD),
                ),
                Span::styled("· ", DIM),
                Span::raw(format!("{gateway_text}{built}")),
            ]),
            Line::from(vec![
                Span::styled("✗ ", Style::new().fg(Color::Red)),
                Span::styled(
                    format!("{failure}{hazard_text}"),
                    Style::new().fg(Color::Red),
                ),
            ]),
        ]
    };
    let fitted: Vec<Line<'static>> = lines
        .into_iter()
        .map(|line| fit_line(line, width))
        .collect();
    frame.render_widget(lines_to_paragraph(fitted), inner);
}

/// Truncates a styled line to `width` cells.
fn fit_line(line: Line<'static>, width: usize) -> Line<'static> {
    let mut used = 0;
    let mut spans = Vec::new();
    for span in line.spans {
        let w = span.width();
        if used + w <= width {
            used += w;
            spans.push(span);
        } else {
            let remaining = width.saturating_sub(used);
            spans.push(Span::styled(fit(&span.content, remaining), span.style));
            break;
        }
    }
    Line::from(spans)
}

// ---- protocol list ---------------------------------------------------------------------------

fn draw_protocols(frame: &mut Frame, area: Rect, lab: &EncounterLab, lang: Lang) {
    let sim = &lab.sim;
    let japanese = lang == Lang::Ja;
    let title = if area.width >= 45 {
        format!(
            "{} (←→)  {}",
            lang.pick("Protocols", "プロトコル"),
            lang.pick("† added in atlas §8.3", "† アトラス§8.3で追加")
        )
    } else {
        format!("{} (←→) †", lang.pick("Protocols", "プロトコル"))
    };
    let frame_block = block(title, Style::new().fg(Color::Gray));
    let inner = frame_block.inner(area);
    frame.render_widget(frame_block, area);
    let rows = usize::from(inner.height);
    let width = usize::from(inner.width);
    if rows == 0 {
        return;
    }
    let total = histsim_core::lab::encounter::PROTOCOL_COUNT;
    let start = lab
        .protocol
        .saturating_sub(rows / 2)
        .min(total.saturating_sub(rows));
    let active = sim.channel().map(|c| c.protocol);
    let code_width = if japanese { 11 } else { 13 };
    let mut lines = Vec::new();
    for index in start..(start + rows).min(total) {
        let protocol = histsim_core::lab::encounter::Protocol::ALL[index];
        let state = sim.availability(protocol);
        let selected = index == lab.protocol;
        let marker = match (selected, active == Some(protocol)) {
            (true, true) => "▶●",
            (true, false) => "▶ ",
            (false, true) => " ●",
            (false, false) => "  ",
        };
        let name_style = if selected {
            Style::new().add_modifier(Modifier::BOLD | Modifier::REVERSED)
        } else if state.can_open() {
            Style::new()
        } else {
            DIM
        };
        let name_width = width.saturating_sub(3 + code_width);
        lines.push(Line::from(vec![
            Span::raw(marker),
            Span::styled(
                pad(protocol.spec().name.get(japanese), name_width),
                name_style,
            ),
            Span::raw(" "),
            Span::styled(
                fit(&availability_code(state, lang), code_width),
                Style::new().fg(status_color(state)),
            ),
        ]));
    }
    frame.render_widget(lines_to_paragraph(lines), inner);
}

// ---- selected protocol and flow --------------------------------------------------------------

fn selected_lines(lab: &EncounterLab, lang: Lang, width: usize) -> Vec<Line<'static>> {
    let sim = &lab.sim;
    let japanese = lang == Lang::Ja;
    let protocol = lab.selected_protocol();
    let spec = protocol.spec();
    let state = sim.availability(protocol);
    let mut lines = Vec::new();
    lines.push(Line::from(vec![
        Span::styled(
            fit(
                &format!("▶ {}", spec.name.get(japanese)),
                width.saturating_sub(24),
            ),
            Style::new().add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            format!(
                "  {} · {} C{}",
                spec.medium.name().get(japanese),
                lang.pick("band ≥", "段階≥"),
                spec.min_band
            ),
            DIM,
        ),
    ]));
    lines.push(Line::from(Span::styled(
        fit(&availability_reason(state, lang), width),
        Style::new().fg(status_color(state)),
    )));
    let compact = width < 56;
    let sep = if compact { " " } else { " · " };
    lines.push(Line::from(Span::styled(
        fit(
            &format!(
                "{} {:.0}%{sep}{} {:.0}%{sep}{} {:.0}%{sep}κ {:.3}{sep}{} ≥{:.2}",
                lang.pick("vol", "量"),
                spec.volume * 100.0,
                lang.pick(if compact { "fr" } else { "friction" }, "摩擦"),
                spec.friction * 100.0,
                lang.pick(if compact { "lk" } else { "leak" }, "漏洩"),
                spec.leakage * 100.0,
                spec.kappa,
                lang.pick("trust", "信頼"),
                sim.trust_need(protocol),
            ),
            width,
        ),
        DIM,
    )));
    let access: Vec<String> = (0..SIDES)
        .map(|i| {
            format!(
                "{}: {}",
                side_label(i),
                access_text(sim.side(i).archetype.access(protocol), lang)
            )
        })
        .collect();
    lines.push(Line::from(Span::raw(fit(&access.join("   "), width))));
    if state.can_open() {
        let flow = sim.flow(protocol);
        let times = if compact { "×" } else { " × " };
        let mut factors = if compact {
            format!(
                "{:.0}%×{:.2}×{:.2}",
                flow.cap * 100.0,
                flow.trust_factor,
                flow.knowledge_factor
            )
        } else {
            format!(
                "{:.0}% × {} {:.2} × {} {:.2}",
                flow.cap * 100.0,
                lang.pick("trust", "信頼"),
                flow.trust_factor,
                lang.pick("know", "知識"),
                flow.knowledge_factor,
            )
        };
        if flow.makeshift_factor != 1.0 {
            factors.push_str(&format!(
                "{times}{} {:.1}",
                lang.pick("makeshift", "仮設"),
                flow.makeshift_factor
            ));
        }
        if flow.upgrade_factor != 1.0 {
            factors.push_str(&format!(
                "{times}{} {:.1}",
                lang.pick("upgrade", "引上"),
                flow.upgrade_factor
            ));
        }
        let v_line = if compact {
            format!(
                "V {factors} = {:.1}%  A {:.1}% B {:.1}%",
                flow.share * 100.0,
                flow.ratio[0] * 100.0,
                flow.ratio[1] * 100.0,
            )
        } else {
            format!(
                "V = {factors} = {:.1}%  V/V₀ A {:.1}% B {:.1}%",
                flow.share * 100.0,
                flow.ratio[0] * 100.0,
                flow.ratio[1] * 100.0,
            )
        };
        lines.push(Line::from(Span::raw(fit(&v_line, width))));
        let partner = [sim.side(1).alloc, sim.side(0).alloc];
        let moves: Vec<String> = (0..SIDES)
            .map(|i| {
                let delta = contamination_delta(
                    spec.kappa,
                    flow.ratio[i],
                    partner[i][2] - sim.side(i).alloc[2],
                    flow.quarantine[i],
                );
                format!(
                    "{} {:+.2}pp/{} (q {:.2})",
                    side_label(i),
                    delta * 100.0,
                    lang.pick("yr", "年"),
                    flow.quarantine[i]
                )
            })
            .collect();
        lines.push(Line::from(Span::raw(fit(
            &format!(
                "{} {}",
                lang.pick("market share drift:", "市場割合の浸透:"),
                moves.join("  ")
            ),
            width,
        ))));
    }
    lines
}

fn draw_selected(frame: &mut Frame, area: Rect, lab: &EncounterLab, lang: Lang) {
    let frame_block = block(
        lang.pick("Selected protocol", "選択中のプロトコル")
            .to_string(),
        Style::new().fg(Color::Gray),
    );
    let inner = frame_block.inner(area);
    frame.render_widget(frame_block, area);
    let lines = selected_lines(lab, lang, usize::from(inner.width));
    frame.render_widget(lines_to_paragraph(lines), inner);
}

fn channel_summary(lab: &EncounterLab, lang: Lang) -> Line<'static> {
    let sim = &lab.sim;
    let japanese = lang == Lang::Ja;
    let text = match sim.channel() {
        Some(c) => {
            let state = if c.suspended > 0 {
                format!(
                    "{} {}{}",
                    lang.pick("suspended", "停止中"),
                    c.suspended,
                    lang.pick("y left", "年")
                )
            } else {
                lang.pick("running", "稼働中").to_string()
            };
            format!(
                "{}: {} · {}{} · {}",
                lang.pick("Channel", "チャネル"),
                c.protocol.spec().name.get(japanese),
                c.years,
                lang.pick("y", "年"),
                state
            )
        }
        None => format!(
            "{}: {}",
            lang.pick("Channel", "チャネル"),
            lang.pick(
                "none (Enter opens the selected protocol)",
                "なし（Enterで選択中を開設）"
            )
        ),
    };
    Line::from(Span::styled(
        text,
        Style::new().add_modifier(Modifier::BOLD),
    ))
}

fn gauge_line(lab: &EncounterLab, lang: Lang, bar_width: usize) -> Line<'static> {
    let sim = &lab.sim;
    Line::from(vec![
        Span::styled(format!("{} ", lang.pick("trust", "信頼")), DIM),
        bar(sim.trust(), bar_width, Color::Green),
        Span::raw(format!(" {:.2}/{:.2}  ", sim.trust(), sim.trust_ceiling())),
        Span::styled(format!("{} ", lang.pick("know", "知識")), DIM),
        bar(sim.knowledge(), bar_width, Color::Cyan),
        Span::raw(format!(" {:.2}  ", sim.knowledge())),
        Span::styled(format!("{} ", lang.pick("imbalance", "不均衡")), DIM),
        bar(sim.imbalance(), bar_width, Color::Red),
        Span::raw(format!(" {:.2}", sim.imbalance())),
    ])
}

fn hazard_line(lab: &EncounterLab, lang: Lang) -> Line<'static> {
    let sim = &lab.sim;
    let protocol = sim
        .channel()
        .map_or(lab.selected_protocol(), |c| c.protocol);
    let label = if sim.channel().is_some() {
        lang.pick("hazard", "ハザード")
    } else {
        lang.pick("hazard if opened", "開設時ハザード")
    };
    let text = match sim.hazard_of(protocol) {
        Some(h) => format!(
            "{label} {:.1}%/{} = {} {:.1} + {} {:.1} + {} {:.1}",
            h.rate * 100.0,
            lang.pick("yr", "年"),
            lang.pick("volume", "量"),
            h.volume_term * 100.0,
            lang.pick("imbalance", "不均衡"),
            h.imbalance_term * 100.0,
            lang.pick("distrust", "不信"),
            h.distrust_term * 100.0,
        ),
        _ => format!("{label}: -"),
    };
    Line::from(Span::styled(text, Style::new().fg(Color::Red)))
}

fn draw_combined(frame: &mut Frame, area: Rect, lab: &EncounterLab, lang: Lang) {
    let sim = &lab.sim;
    let channel = match sim.channel() {
        Some(c) => format!(
            "{} {}{}{}",
            protocol_name(c.protocol, lang),
            c.years,
            lang.pick("y", "年"),
            if c.suspended > 0 { " ⏸" } else { "" }
        ),
        None => lang.pick("no channel", "チャネルなし").to_string(),
    };
    let title = format!("{} · {}", lang.pick("Selected", "選択中"), channel);
    let frame_block = block(
        fit(&title, usize::from(area.width).saturating_sub(4)),
        Style::new().fg(Color::Gray),
    );
    let inner = frame_block.inner(area);
    frame.render_widget(frame_block, area);
    let width = usize::from(inner.width);
    let all = selected_lines(lab, lang, width);
    // Name, reason and parameters, then the volume line (or the access line when it cannot run).
    let mut lines: Vec<Line<'static>> = all.iter().take(3).cloned().collect();
    lines.push(all.get(4).or(all.get(3)).cloned().unwrap_or_default());
    let protocol = sim
        .channel()
        .map_or(lab.selected_protocol(), |c| c.protocol);
    let hazard = sim
        .hazard_of(protocol)
        .map_or("-".to_string(), |h| format!("{:.1}%", h.rate * 100.0));
    let know = match lang {
        Lang::En => format!(" · know {:.2}", sim.knowledge()),
        Lang::Ja => String::new(),
    };
    lines.push(Line::from(Span::styled(
        fit(
            &format!(
                "{} {:.2}{know} · {} {:.2} · {} {hazard}",
                lang.pick("trust", "信頼"),
                sim.trust(),
                lang.pick("imb", "不均衡"),
                sim.imbalance(),
                lang.pick("haz", "ハザード"),
            ),
            width,
        ),
        Style::new().fg(Color::Green),
    )));
    lines.truncate(usize::from(inner.height));
    frame.render_widget(lines_to_paragraph(lines), inner);
}

// ---- why this year ---------------------------------------------------------------------------

fn draw_why(frame: &mut Frame, area: Rect, lab: &EncounterLab, lang: Lang) {
    let sim = &lab.sim;
    let japanese = lang == Lang::Ja;
    let frame_block = block(
        format!(
            "{} ({}{})",
            lang.pick("Why this year", "この1年の理由"),
            lang.pick("year ", ""),
            sim.year()
        ),
        Style::new().fg(Color::Gray),
    );
    let inner = frame_block.inner(area);
    frame.render_widget(frame_block, area);
    let width = usize::from(inner.width);
    let report = sim.report();
    let ran = report
        .protocol
        .filter(|p| sim.channel().map(|c| c.protocol) != Some(*p));
    let mut summary = channel_summary(lab, lang);
    if let Some(p) = ran {
        summary.spans.push(Span::styled(
            format!(
                " · {} {}",
                lang.pick("last year ran", "前年の稼働"),
                protocol_name(p, lang)
            ),
            DIM,
        ));
    }
    let mut lines = vec![
        fit_line(summary, width),
        fit_line(gauge_line(lab, lang, 4), width),
    ];
    if report.suspended {
        lines.push(Line::from(Span::styled(
            lang.pick(
                "Suspended after a failure: no flow, trust slowly recovers.",
                "失敗後の停止中: 流量なし、信頼はゆっくり回復する。",
            ),
            Style::new().fg(Color::Yellow),
        )));
    } else if report.protocol.is_some() {
        let t = report.trust;
        lines.push(Line::from(Span::raw(fit(
            &format!(
                "{} {:+.3} = {} {:+.3} + {} {:+.3} + {} {:+.3}",
                lang.pick("trust Δ", "信頼Δ"),
                t.total(),
                lang.pick("protocol", "プロトコル"),
                t.protocol,
                lang.pick("fairness", "公平"),
                t.fairness,
                lang.pick("imbalance", "不均衡"),
                t.imbalance
            ),
            width,
        ))));
        lines.push(Line::from(Span::raw(fit(
            &format!(
                "{} A {:+.3}  B {:+.3}   {} A {:.2}  B {:.2}   {} {:+.2}",
                lang.pick("gain", "利得"),
                report.gain[0],
                report.gain[1],
                lang.pick("dependency", "依存"),
                sim.side(0).dependency,
                sim.side(1).dependency,
                lang.pick("ledger", "収支"),
                sim.balance()
            ),
            width,
        ))));
        for (i, color) in SIDE_COLORS.iter().enumerate() {
            let moved = report.contamination[i];
            let parts: Vec<String> = (0..ALLOC_PARTS)
                .map(|p| {
                    format!(
                        "{} {:+.2}pp",
                        alloc_part_name(p).get(japanese),
                        moved[p] * 100.0
                    )
                })
                .collect();
            lines.push(Line::from(Span::styled(
                fit(
                    &format!(
                        "{} {}: {}",
                        lang.pick("contamination", "浸透"),
                        side_label(i),
                        parts.join("  ")
                    ),
                    width,
                ),
                Style::new().fg(*color),
            )));
        }
    } else {
        lines.push(Line::from(Span::styled(
            lang.pick(
                "No channel ran. Trust and knowledge of the partner decay slowly.",
                "チャネルは稼働していない。信頼と相手の知識はゆっくり減衰する。",
            ),
            DIM,
        )));
    }
    lines.push(fit_line(hazard_line(lab, lang), width));
    lines.truncate(usize::from(inner.height));
    frame.render_widget(lines_to_paragraph(lines), inner);
}

// ---- log -------------------------------------------------------------------------------------

fn notice_text(notice: Notice, lang: Lang) -> (String, Color) {
    match notice {
        Notice::Refused(state) => (
            format!(
                "{} {}",
                lang.pick("Cannot open:", "開設できない:"),
                availability_reason(state, lang)
            ),
            Color::Red,
        ),
        Notice::BuildFailed(error) => (build_error_text(error, lang), Color::Red),
        Notice::Built => (
            lang.pick(
                "Gateway built; treasury paid.",
                "ゲートウェイを設置し、財政を支払った。",
            )
            .to_string(),
            Color::Green,
        ),
        Notice::NoChannel => (
            lang.pick("No channel is open.", "開いているチャネルはない。")
                .to_string(),
            Color::Yellow,
        ),
    }
}

fn draw_log(frame: &mut Frame, area: Rect, lab: &EncounterLab, lang: Lang) {
    let frame_block = block(
        lang.pick("Events and causes", "出来事と原因").to_string(),
        Style::new().fg(Color::Gray),
    );
    let inner = frame_block.inner(area);
    frame.render_widget(frame_block, area);
    let width = usize::from(inner.width);
    let rows = usize::from(inner.height);
    let mut lines: Vec<Line<'static>> = Vec::new();
    if let Some(notice) = lab.notice {
        let (text, color) = notice_text(notice, lang);
        for line in wrap(&format!("» {text}"), width, 2) {
            lines.push(Line::from(Span::styled(line, Style::new().fg(color))));
        }
    }
    for entry in lab.sim.log().iter().rev() {
        if lines.len() >= rows {
            break;
        }
        let text = describe_event(entry, lang);
        let wrapped = wrap(&text, width, 3);
        let color = match entry.event {
            histsim_core::lab::encounter::Event::Failure { .. } => Color::Red,
            histsim_core::lab::encounter::Event::Lapsed { .. } => Color::Yellow,
            histsim_core::lab::encounter::Event::Dependent { .. } => Color::LightRed,
            _ => Color::Gray,
        };
        for line in wrapped {
            lines.push(Line::from(Span::styled(line, Style::new().fg(color))));
        }
    }
    if lines.is_empty() {
        let hint = lang.pick(
            "Nothing yet. Enter opens the selected protocol; Space runs 10 years.",
            "まだ何もない。Enterで選択中を開設、Spaceで10年進める。",
        );
        for line in wrap(hint, width, 2) {
            lines.push(Line::from(Span::styled(line, DIM)));
        }
    }
    lines.truncate(rows);
    frame.render_widget(lines_to_paragraph(lines), inner);
}
