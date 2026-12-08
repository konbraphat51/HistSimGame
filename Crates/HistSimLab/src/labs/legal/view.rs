//! Drawing of the Law and Agency lab: clause ladders, procedure pipeline, stock gauges, tension, detail and event log.

use histsim_core::lab::legal::{BillOutcome, Domain, Event, LEVEL_COUNT, StageMode, Stock};
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph};

use super::describe::{cause_text, describe, level_name, stock_label};
use super::{LegalLab, Notice, Pane};
use crate::i18n::Lang;
use crate::widgets::bar;

const DIM: Style = Style::new().fg(Color::DarkGray);

fn text_width(text: &str) -> usize {
    Span::raw(text).width()
}

/// Cuts `text` to at most `width` display cells.
fn fit(text: &str, width: usize) -> String {
    let mut out = String::new();
    let mut used = 0;
    for c in text.chars() {
        let w = Span::raw(c.to_string()).width();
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

/// Splits `text` into lines of at most `width` display cells.
fn wrap(text: &str, width: usize) -> Vec<String> {
    let width = width.max(8);
    let mut lines = Vec::new();
    let mut current = String::new();
    let mut used = 0;
    for c in text.chars() {
        let w = Span::raw(c.to_string()).width();
        if used + w > width {
            lines.push(std::mem::take(&mut current));
            current.push(' ');
            current.push(' ');
            used = 2;
        }
        current.push(c);
        used += w;
    }
    lines.push(current);
    lines
}

fn cost_text(amounts: &[f64; 5]) -> String {
    let symbols = ["c", "a", "k", "f", "l"];
    let parts: Vec<String> = amounts
        .iter()
        .zip(symbols)
        .filter(|(a, _)| **a > 1e-9)
        .map(|(a, s)| format!("{s}{}", format!("{a:.2}").trim_start_matches('0')))
        .collect();
    if parts.is_empty() {
        "-".to_string()
    } else {
        parts.join(" ")
    }
}

fn tension_color(value: f64) -> Color {
    match value {
        v if v < 0.2 => Color::Green,
        v if v < 0.4 => Color::Yellow,
        _ => Color::Red,
    }
}

fn pane_block(title: String, focused: bool) -> Block<'static> {
    let style = if focused {
        Style::new().fg(Color::Cyan)
    } else {
        DIM
    };
    Block::default()
        .borders(Borders::ALL)
        .border_style(style)
        .title(Span::styled(
            format!(" {title} "),
            style.add_modifier(Modifier::BOLD),
        ))
}

/// Draws the whole lab into `area`.
pub fn draw(frame: &mut Frame, area: Rect, lab: &LegalLab, lang: Lang) {
    if area.width < 40 || area.height < 12 {
        frame.render_widget(
            Paragraph::new(lang.pick("Terminal too small.", "端末が小さすぎます。")),
            area,
        );
        return;
    }
    let wide = area.width >= 100;
    let tall = area.height >= 34;
    let left_width = if wide { 66 } else { 46 };
    let [left, right] =
        Layout::horizontal([Constraint::Length(left_width), Constraint::Min(0)]).areas(area);
    let ladder_height = if tall { 16 } else { 11 };
    let [ladders, pipeline] =
        Layout::vertical([Constraint::Length(ladder_height), Constraint::Min(0)]).areas(left);
    draw_ladders(frame, ladders, lab, lang, tall);
    draw_pipeline(frame, pipeline, lab, lang, tall);
    let detail_height = if tall { 12 } else { 0 };
    let [stocks, tension, detail, log] = Layout::vertical([
        Constraint::Length(7),
        Constraint::Length(3),
        Constraint::Length(detail_height),
        Constraint::Min(0),
    ])
    .areas(right);
    draw_stocks(frame, stocks, lab, lang);
    draw_tension(frame, tension, lab, lang);
    if tall {
        draw_detail(frame, detail, lab, lang);
    }
    draw_log(frame, log, lab, lang);
}

// ---- clause ladders --------------------------------------------------------------------------

fn draw_ladders(frame: &mut Frame, area: Rect, lab: &LegalLab, lang: Lang, tall: bool) {
    let sim = &lab.sim;
    let ja = lang == Lang::Ja;
    let year = sim.season() / 4 + 1;
    let title = format!(
        "{} · {} {} · {}",
        lang.pick("Clause ladders", "条項の階段"),
        lang.pick("Year", "年"),
        year,
        sim.spec().name.get(ja)
    );
    let block = pane_block(title, lab.focus == Pane::Ladders);
    let inner = block.inner(area);
    frame.render_widget(block, area);
    let inner_width = inner.width as usize;
    let mut lines: Vec<Line> = Vec::new();
    let name_width = 10;
    let cell_width = if tall { inner_width / LEVEL_COUNT } else { 4 };
    for (i, domain) in Domain::ALL.into_iter().enumerate() {
        let selected = i == lab.domain;
        let arrow = if selected { "▶" } else { " " };
        let name_style = if selected {
            Style::new().add_modifier(Modifier::BOLD)
        } else {
            Style::new()
        };
        let cells = ladder_cells(lab, domain, cell_width, lang, selected, !tall);
        if tall {
            let t = sim.domain_tension(domain).min(1.0);
            let mut header = vec![
                Span::styled(
                    format!("{arrow} {}", pad(domain.name().get(ja), 24)),
                    name_style,
                ),
                Span::styled(format!("{} ", lang.pick("tension", "緊張")), DIM),
                bar(t, 10, tension_color(t * 0.6)),
            ];
            if sim.resistance(domain) > 0.25 {
                header.push(Span::styled(
                    format!(" {}", lang.pick("holders resist", "有力者が抵抗")),
                    Style::new().fg(Color::Magenta),
                ));
            }
            lines.push(Line::from(header));
            lines.push(Line::from(cells));
        } else {
            let mut spans = vec![Span::styled(
                format!(
                    "{arrow}{}",
                    pad(domain.short_name().get(ja), name_width - 1)
                ),
                name_style,
            )];
            spans.extend(cells);
            let law = match sim.jure(domain) {
                Some(level) => level_name(lang, domain, level),
                None => lang.pick("custom", "慣習"),
            };
            let used = name_width + cell_width * LEVEL_COUNT;
            spans.push(Span::styled(
                fit(law, inner_width.saturating_sub(used)),
                DIM,
            ));
            lines.push(Line::from(spans));
        }
    }
    lines.extend(rung_lines(lab, lang, inner_width));
    lines.push(match lab.notice {
        Some(notice) => Line::from(Span::styled(
            fit(&notice_text(lang, notice), inner_width),
            Style::new().fg(Color::Red),
        )),
        None if tall => legend_line(lab, lang, tall),
        None => Line::from(Span::styled(
            fit(&domain_summary(lab, lang), inner_width),
            DIM,
        )),
    });
    if tall {
        lines.push(Line::from(Span::styled(
            fit(&domain_summary(lab, lang), inner_width),
            DIM,
        )));
    }
    frame.render_widget(Paragraph::new(lines), inner);
}

/// Names of the selected domain's rungs, wrapped over at most two lines (compact layout).
fn rung_lines(lab: &LegalLab, lang: Lang, width: usize) -> Vec<Line<'static>> {
    let domain = lab.selected_domain();
    let sim = &lab.sim;
    let facto = sim.observed_facto(domain).round() as usize;
    let mut lines: Vec<Vec<Span<'static>>> = vec![Vec::new()];
    let mut used = 0;
    for level in 0..LEVEL_COUNT {
        let text = format!("{}.{} ", level + 1, level_name(lang, domain, level));
        let cells = text_width(&text);
        if used + cells > width && lines.len() < 2 {
            lines.push(Vec::new());
            used = 0;
        }
        let style = if sim.jure(domain) == Some(level) {
            Style::new().fg(Color::Green).add_modifier(Modifier::BOLD)
        } else if facto == level {
            Style::new().fg(Color::Yellow)
        } else if lab.target == level {
            Style::new().fg(Color::Cyan)
        } else {
            DIM
        };
        used += cells;
        if let Some(line) = lines.last_mut() {
            line.push(Span::styled(text, style));
        }
    }
    lines
        .into_iter()
        .map(|spans| Line::from(fit_spans(Line::from(spans), width)))
        .collect()
}

/// Builds the five ladder cells of `domain`, marking law, practice, target and norm; `compact` shows marks only.
fn ladder_cells(
    lab: &LegalLab,
    domain: Domain,
    width: usize,
    lang: Lang,
    selected: bool,
    compact: bool,
) -> Vec<Span<'static>> {
    let show_norm = !compact;
    let sim = &lab.sim;
    let jure = sim.jure(domain);
    let facto = sim.observed_facto(domain).round() as usize;
    let norm = sim.norm(domain).round() as usize;
    (0..LEVEL_COUNT)
        .map(|level| {
            let is_jure = jure == Some(level);
            let is_facto = facto == level;
            let is_target = selected && lab.target == level && jure != Some(level);
            let mut marks = String::new();
            if is_jure {
                marks.push('■');
            }
            if is_facto {
                marks.push('◆');
            }
            if is_target {
                marks.push('▷');
            }
            if show_norm && norm == level {
                marks.push('○');
            }
            let label = match (compact, marks.is_empty()) {
                (true, true) => "·".to_string(),
                (true, false) => marks,
                (false, _) => format!("{marks}{}", level_name(lang, domain, level)),
            };
            let text = pad(&fit(&label, width.saturating_sub(1)), width);
            let style = if is_jure {
                Style::new().fg(Color::Green).add_modifier(Modifier::BOLD)
            } else if is_facto {
                Style::new().fg(Color::Yellow)
            } else if is_target {
                Style::new()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::UNDERLINED)
            } else {
                DIM
            };
            Span::styled(text, style)
        })
        .collect()
}

fn legend_line(lab: &LegalLab, lang: Lang, tall: bool) -> Line<'static> {
    let mut spans = vec![
        Span::styled("■", Style::new().fg(Color::Green)),
        Span::raw(lang.pick(" law ", " 法 ")),
        Span::styled("◆", Style::new().fg(Color::Yellow)),
        Span::raw(lang.pick(" practice ", " 実態 ")),
        Span::styled("▷", Style::new().fg(Color::Cyan)),
        Span::raw(lang.pick(" target ", " 目標 ")),
    ];
    if tall {
        spans.push(Span::raw(lang.pick("○ custom ", "○ 慣習 ")));
    }
    if lab.sim.spec().reporting_bias > 0.0 {
        spans.push(Span::styled(
            lang.pick("(practice as reported)", "（実態は報告ベース）"),
            Style::new().fg(Color::Magenta),
        ));
    }
    Line::from(spans)
}

fn domain_summary(lab: &LegalLab, lang: Lang) -> String {
    let sim = &lab.sim;
    let domain = lab.selected_domain();
    let target = level_name(lang, domain, lab.target);
    match sim.jure(domain) {
        Some(level) => format!(
            "{}: {} → {} | {} {:.1} | {} {:.1}",
            domain.name().get(lang == Lang::Ja),
            level_name(lang, domain, level),
            target,
            lang.pick("practice", "実態"),
            sim.observed_facto(domain),
            lang.pick("norm", "規範"),
            sim.norm(domain)
        ),
        None => format!(
            "{}: {} {:.1} ({})",
            domain.name().get(lang == Lang::Ja),
            lang.pick("custom", "慣習"),
            sim.facto(domain),
            lang.pick("drifts with culture", "文化とともに漂う")
        ),
    }
}

fn notice_text(lang: Lang, notice: Notice) -> String {
    match notice {
        Notice::Customary => lang
            .pick(
                "No writing: nothing can be enacted here.",
                "文字がない: ここでは何も制定できない。",
            )
            .to_string(),
        Notice::NoChange => lang
            .pick(
                "Choose a target level different from the law (←→).",
                "法と異なる目標段階を選ぶ（←→）。",
            )
            .to_string(),
        Notice::BillPending => lang
            .pick(
                "A bill is pending; withdraw it (w) or wait.",
                "法案が審議中。撤回(w)か待機。",
            )
            .to_string(),
        Notice::NothingToAct => lang
            .pick(
                "Nobody to bargain with: no pending bill or no veto player ahead.",
                "取引相手がいない（法案なし、または拒否権者なし）。",
            )
            .to_string(),
        Notice::Short(stock) => format!(
            "{} {}",
            stock.symbol(),
            lang.pick("is too low for that.", "が不足している。")
        ),
    }
}

// ---- procedure pipeline ----------------------------------------------------------------------

fn draw_pipeline(frame: &mut Frame, area: Rect, lab: &LegalLab, lang: Lang, tall: bool) {
    let sim = &lab.sim;
    let ja = lang == Lang::Ja;
    let title = lang.pick("Law-change procedure", "立法手続");
    let block = pane_block(title.to_string(), lab.focus == Pane::Pipeline);
    let inner = block.inner(area);
    frame.render_widget(block, area);
    let width = inner.width as usize;
    let mut lines: Vec<Line> = Vec::new();
    if !sim.spec().writing {
        lines.push(Line::from(Span::styled(
            sim.spec().blurb.get(ja),
            Style::new().fg(Color::Yellow),
        )));
        lines.push(Line::from(lang.pick(
            "Consensus at the fire can only bless a practice after it has spread.",
            "焚き火の合議は、広まった慣行を追認できるだけ。",
        )));
        lines.push(Line::from(lang.pick(
            "Press a to try another polity: the same bill there has a procedure.",
            "a で別の体制へ。同じ法案にも手続が現れる。",
        )));
        frame.render_widget(Paragraph::new(lines), inner);
        return;
    }
    let domain = lab.selected_domain();
    let (header_domain, from, target, first_open, pending) = match sim.bill() {
        Some(bill) => (bill.domain, bill.from, bill.target, bill.stage, true),
        None => (domain, sim.jure(domain).unwrap_or(0), lab.target, 0, false),
    };
    let header = if pending {
        format!(
            "{} {}: {} → {}",
            lang.pick("Pending bill", "審議中の法案"),
            header_domain.name().get(ja),
            level_name(lang, header_domain, from),
            level_name(lang, header_domain, target)
        )
    } else if from == target {
        lang.pick(
            "Preview: pick a target different from the law (←→), then Enter.",
            "プレビュー: 法と異なる目標を選び(←→)、Enter。",
        )
        .to_string()
    } else {
        format!(
            "{} {}: {} → {}  (Enter)",
            lang.pick("Preview", "プレビュー"),
            header_domain.name().get(ja),
            level_name(lang, header_domain, from),
            level_name(lang, header_domain, target)
        )
    };
    lines.push(Line::from(Span::styled(
        fit(&header, width),
        Style::new().add_modifier(Modifier::BOLD),
    )));
    if from == target && !pending {
        frame.render_widget(Paragraph::new(lines), inner);
        return;
    }
    let selected = lab.selected_player();
    let detail_stage = selected.map(|(s, _)| s).filter(|_| pending).or_else(|| {
        (!pending && tall)
            .then(|| sim.spec().stages.iter().position(|s| !s.players.is_empty()))
            .flatten()
    });
    for (s, stage) in sim.spec().stages.iter().enumerate() {
        let assessment = sim.assess(s, header_domain, target);
        let (icon, color) = match sim.bill() {
            Some(bill) if s < bill.stage => ("✓", Color::Green),
            Some(bill) if s == bill.stage && bill.attempts > 0 => ("✗", Color::Red),
            Some(bill) if s == bill.stage => ("▶", Color::Yellow),
            _ => ("·", Color::DarkGray),
        };
        let done = sim.bill().is_some_and(|b| s < b.stage);
        let probability = if done {
            "  ✓ ".to_string()
        } else {
            format!("{:>3.0}%", assessment.probability * 100.0)
        };
        let mode = match stage.mode {
            StageMode::Majority => lang.pick("vote", "採決"),
            StageMode::Veto => lang.pick("veto", "拒否権"),
        };
        let mode = if width >= 56 { mode } else { "" };
        let right = format!(
            "{probability} {} {mode}·{}{}",
            cost_text(&stage.cost.as_array()),
            stage.duration,
            lang.pick("s", "季")
        );
        let name_width = width.saturating_sub(3 + text_width(&right));
        let text = format!(
            "{} {right}",
            pad(&format!("{}. {}", s + 1, stage.name.get(ja)), name_width)
        );
        lines.push(Line::from(vec![
            Span::styled(format!("{icon} "), Style::new().fg(color)),
            Span::raw(fit(&text, width.saturating_sub(2))),
        ]));
        if detail_stage == Some(s) {
            lines.extend(player_lines(
                lab,
                s,
                header_domain,
                target,
                selected,
                lang,
                width,
            ));
        }
    }
    let expected = sim.expected_pass(header_domain, target, first_open);
    let cost = sim.procedure_cost(first_open);
    lines.push(Line::from(Span::styled(
        fit(
            &format!(
                "{} {:.0}% · {} {}",
                lang.pick(
                    "Chance to pass all remaining stages:",
                    "残る全段階を通る確率:"
                ),
                expected * 100.0,
                lang.pick("one attempt each:", "各1回の費用:"),
                cost_text(&cost)
            ),
            width,
        ),
        DIM,
    )));
    frame.render_widget(Paragraph::new(lines), inner);
}

fn player_lines(
    lab: &LegalLab,
    stage: usize,
    domain: Domain,
    target: usize,
    selected: Option<(usize, usize)>,
    lang: Lang,
    width: usize,
) -> Vec<Line<'static>> {
    let sim = &lab.sim;
    let ja = lang == Lang::Ja;
    let assessment = sim.assess(stage, domain, target);
    let mut lines = Vec::new();
    if let Some(share) = assessment.support_share {
        lines.push(Line::from(Span::styled(
            fit(
                &format!(
                    "    {} {:.0}% ({} 50%)",
                    lang.pick("expected seat support", "見込み議席支持"),
                    share * 100.0,
                    lang.pick("needs", "必要")
                ),
                width,
            ),
            DIM,
        )));
    }
    for (p, (player, view)) in sim.spec().stages[stage]
        .players
        .iter()
        .zip(&assessment.players)
        .enumerate()
    {
        let marker = if selected == Some((stage, p)) {
            "▸"
        } else {
            " "
        };
        let text = format!(
            "  {marker} {}  ΔU{:+.1} {}{:+.1} → {:.0}%",
            pad(player.name.get(ja), 22),
            view.utility,
            lang.pick("pay", "供与"),
            view.transfer,
            view.support * 100.0
        );
        let color = match view.support {
            s if s >= 0.66 => Color::Green,
            s if s >= 0.4 => Color::Yellow,
            _ => Color::Red,
        };
        let style = if selected == Some((stage, p)) {
            Style::new().fg(color).add_modifier(Modifier::BOLD)
        } else {
            Style::new().fg(color)
        };
        lines.push(Line::from(Span::styled(fit(&text, width), style)));
    }
    lines
}

// ---- stocks, tension, detail, log ------------------------------------------------------------

fn draw_stocks(frame: &mut Frame, area: Rect, lab: &LegalLab, lang: Lang) {
    let sim = &lab.sim;
    let block = pane_block(
        lang.pick("Agency stocks", "行為能力の資源").to_string(),
        lab.focus == Pane::Stocks,
    );
    let inner = block.inner(area);
    frame.render_widget(block, area);
    let width = inner.width as usize;
    let roomy = width >= 48;
    let all_causes = lab.focus == Pane::Stocks;
    let colors = [
        Color::Cyan,
        Color::Blue,
        Color::Magenta,
        Color::Yellow,
        Color::Green,
    ];
    let lines: Vec<Line> = Stock::ALL
        .into_iter()
        .map(|stock| {
            let value = sim.stocks().get(stock);
            let delta = sim.delta(stock);
            let label = if roomy {
                pad(&stock_label(lang, stock), 22)
            } else {
                pad(stock.symbol(), 4)
            };
            let delta_color = match delta {
                d if d > 0.0005 => Color::Green,
                d if d < -0.0005 => Color::Red,
                _ => Color::DarkGray,
            };
            let mut spans = vec![
                Span::raw(label),
                bar(value, if roomy { 10 } else { 8 }, colors[stock.index()]),
                Span::raw(format!(" {value:.2} ")),
                Span::styled(format!("{delta:+.2}"), Style::new().fg(delta_color)),
            ];
            let limit = if all_causes { 4 } else { 2 };
            if roomy || all_causes {
                let causes: Vec<String> = sim
                    .causes(stock)
                    .into_iter()
                    .take(limit)
                    .map(|(c, a)| format!("{}{:+.2}", cause_text(lang, c), a))
                    .collect();
                spans.push(Span::styled(format!("  {}", causes.join(" ")), DIM));
            }
            Line::from(spans).patch_style(Style::new())
        })
        .collect();
    let lines: Vec<Line> = lines
        .into_iter()
        .map(|l| Line::from(fit_spans(l, width)))
        .collect();
    frame.render_widget(Paragraph::new(lines), inner);
}

/// Truncates a line's spans to `width` display cells.
fn fit_spans(line: Line<'static>, width: usize) -> Vec<Span<'static>> {
    let mut out = Vec::new();
    let mut used = 0;
    for span in line.spans {
        let remaining = width.saturating_sub(used);
        if remaining == 0 {
            break;
        }
        let content = fit(&span.content, remaining);
        used += text_width(&content);
        out.push(Span::styled(content, span.style));
    }
    out
}

fn draw_tension(frame: &mut Frame, area: Rect, lab: &LegalLab, lang: Lang) {
    let sim = &lab.sim;
    let block = pane_block(
        lang.pick("Legitimacy tension T", "正統性の緊張 T")
            .to_string(),
        false,
    );
    let inner = block.inner(area);
    frame.render_widget(block, area);
    let width = inner.width as usize;
    let line = if !sim.spec().writing {
        Line::from(Span::styled(
            lang.pick(
                "No written law, so no gap: practice is custom.",
                "成文法がなく乖離もない。実践＝慣習。",
            ),
            DIM,
        ))
    } else {
        let shown = if sim.spec().reporting_bias > 0.0 {
            sim.observed_tension()
        } else {
            sim.tension()
        };
        let mut spans = vec![
            bar(shown, 14, tension_color(shown)),
            Span::raw(format!(" {shown:.2}")),
        ];
        if sim.spec().reporting_bias > 0.0 {
            spans.push(Span::styled(
                format!(" ({} {:.2})", lang.pick("true", "実際"), sim.tension()),
                Style::new().fg(Color::Magenta),
            ));
        }
        spans.push(Span::styled(
            format!(
                "  {} {:.0}% {} {:.0}%",
                lang.pick("evasion", "法逃れ"),
                sim.evasion_risk() * 100.0,
                lang.pick("revolt", "反乱"),
                sim.revolt_risk() * 100.0
            ),
            DIM,
        ));
        Line::from(fit_spans(Line::from(spans), width))
    };
    frame.render_widget(Paragraph::new(line), inner);
}

fn draw_detail(frame: &mut Frame, area: Rect, lab: &LegalLab, lang: Lang) {
    let sim = &lab.sim;
    let ja = lang == Lang::Ja;
    let domain = lab.selected_domain();
    let block = pane_block(
        format!(
            "{}: {}",
            lang.pick("Why practice moves", "実態が動く理由"),
            domain.name().get(ja)
        ),
        false,
    );
    let inner = block.inner(area);
    frame.render_widget(block, area);
    let width = inner.width as usize;
    let mut lines: Vec<String> = Vec::new();
    if sim.spec().writing {
        let e = sim.enforcement(domain);
        lines.push(
            lang.pick(
                "e = infra × att × agents × comp × (1−.8·resist) + .35·push",
                "e = インフラ × att × 現場 × comp × (1−.8·抵抗) + .35·強化",
            )
            .to_string(),
        );
        lines.push(format!(
            "  = {:.2} × {:.2} × {:.2} × {:.2} × (1−.8·{:.2}) + .35·{:.2}",
            e.infra,
            0.3 + 0.7 * e.attention,
            e.loyalty,
            0.4 + 0.6 * e.compliance,
            e.resistance,
            e.push
        ));
        lines.push("  att = .3+.7·S_a, comp = .4+.6·S_l".to_string());
        lines.push(format!(
            "= {:.2} → {} {:.0}% {}",
            e.effective,
            lang.pick("practice closes", "実態は毎季"),
            (0.8 * e.effective * 100.0).min(100.0),
            lang.pick("of the gap per season", "の差を埋める")
        ));
        let loser = sim
            .holder(domain)
            .and_then(|(s, p)| sim.spec().stages.get(s)?.players.get(p));
        if let Some(player) = loser {
            lines.push(format!(
                "{}: {} ({:.0}%)",
                lang.pick("Strongest loser", "最大の敗者"),
                player.name.get(ja),
                sim.resistance(domain) * 100.0
            ));
        }
    } else {
        lines.push(
            lang.pick(
                "Custom has no enforcer: practice is whatever people do.",
                "慣習に執行者はいない。実践は人々の行いそのもの。",
            )
            .to_string(),
        );
    }
    lines.push(
        lang.pick("Closed bills (all polities):", "終了した法案（全体制）:")
            .to_string(),
    );
    for record in sim.records().iter().rev().take(4) {
        let outcome = match record.outcome {
            BillOutcome::Enacted => lang.pick("enacted", "成立"),
            BillOutcome::Lapsed => lang.pick("lapsed", "廃案"),
            BillOutcome::Withdrawn => lang.pick("withdrawn", "撤回"),
        };
        lines.push(format!(
            "{}: {}→{} {} {}{} {} {}",
            record.archetype.spec().name.get(ja),
            record.domain.name().get(ja),
            level_name(lang, record.domain, record.target),
            outcome,
            record.seasons,
            lang.pick("s", "季"),
            cost_text(&record.spent),
            if record.failures > 0 {
                format!("✗{}", record.failures)
            } else {
                String::new()
            }
        ));
    }
    let lines: Vec<Line> = lines
        .iter()
        .map(|l| Line::from(Span::raw(fit(l, width))))
        .collect();
    frame.render_widget(Paragraph::new(lines), inner);
}

fn draw_log(frame: &mut Frame, area: Rect, lab: &LegalLab, lang: Lang) {
    let sim = &lab.sim;
    let block = pane_block(
        lang.pick("Event log", "出来事").to_string(),
        lab.focus == Pane::Log,
    );
    let inner = block.inner(area);
    frame.render_widget(block, area);
    let height = inner.height as usize;
    let width = inner.width as usize;
    let end = sim.log().len().saturating_sub(lab.log_scroll);
    let mut collected: Vec<Line> = Vec::new();
    for entry in sim.log()[..end].iter().rev() {
        let style = event_style(&entry.event);
        let mut wrapped = wrap(&describe(lang, entry), width);
        wrapped.reverse();
        for text in wrapped {
            collected.push(Line::from(Span::styled(text, style)));
        }
        if collected.len() >= height {
            break;
        }
    }
    collected.truncate(height);
    collected.reverse();
    frame.render_widget(Paragraph::new(collected), inner);
}

fn event_style(event: &Event) -> Style {
    match event {
        Event::Enacted { .. } => Style::new().fg(Color::Green).add_modifier(Modifier::BOLD),
        Event::StageBlocked { .. } | Event::Lapsed { .. } | Event::Revolt { .. } => {
            Style::new().fg(Color::Red)
        }
        Event::Stalled { .. } | Event::Evasion { .. } | Event::Exemption { .. } => {
            Style::new().fg(Color::Yellow)
        }
        Event::StagePassed { .. } => Style::new().fg(Color::Green),
        Event::CustomShifted { .. } | Event::PracticeShifted { .. } => Style::new().fg(Color::Cyan),
        _ => Style::new(),
    }
}
