//! Drawing of the firm lab: host and verbs, stocks with the binding tag, figures with causes, the year log, comparison.

use histsim_core::lab::firm::{Binding, Figure, Host, Stock, Verb};
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph};

use super::text::{
    absence_text, blocked_text, cause_keeps, cause_name, event_text, figure_label, figure_value,
    host_class, host_loop, host_name, host_short, risk_label, stock_label, stock_short,
    stock_symbol, verb_desc, verb_name, yardstick_name,
};
use super::{COMPARE_YEARS, FirmLab, Notice};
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
    for word in text.split_inclusive([' ', '、', '。', '，']) {
        let w = text_width(word);
        if used + w > width && !current.is_empty() {
            lines.push(std::mem::take(&mut current));
            used = 0;
        }
        if w > width {
            for c in word.chars() {
                let cw = Span::raw(c.to_string()).width();
                if used + cw > width {
                    lines.push(std::mem::take(&mut current));
                    used = 0;
                }
                current.push(c);
                used += cw;
            }
        } else {
            current.push_str(word);
            used += w;
        }
    }
    if !current.is_empty() {
        lines.push(current);
    }
    lines
}

fn wrapped(text: &str, width: usize, style: Style) -> Vec<Line<'static>> {
    wrap(text, width)
        .into_iter()
        .map(|l| Line::from(Span::styled(l, style)))
        .collect()
}

fn block(title: String) -> Block<'static> {
    Block::default()
        .borders(Borders::ALL)
        .border_style(DIM)
        .title(Span::styled(
            format!(" {title} "),
            Style::new().add_modifier(Modifier::BOLD),
        ))
}

fn stock_color(value: f64) -> Color {
    match value {
        v if v < 0.25 => Color::Red,
        v if v < 0.5 => Color::Yellow,
        _ => Color::Green,
    }
}

/// Draws the whole lab into `area`.
pub fn draw(frame: &mut Frame, area: Rect, lab: &FirmLab, lang: Lang) {
    if area.width < 50 || area.height < 14 {
        frame.render_widget(
            Paragraph::new(lang.pick("Terminal too small.", "端末が小さすぎます。")),
            area,
        );
        return;
    }
    if lab.show_compare {
        draw_compare(frame, area, lab, lang);
        return;
    }
    if area.width >= 110 {
        let [left, centre, right] = Layout::horizontal([
            Constraint::Length(38),
            Constraint::Length(46),
            Constraint::Min(0),
        ])
        .areas(area);
        draw_left(frame, left, lab, lang, true);
        let [stocks, figures] =
            Layout::vertical([Constraint::Length(10), Constraint::Min(0)]).areas(centre);
        draw_stocks(frame, stocks, lab, lang, true);
        draw_figures(frame, figures, lab, lang, false);
        draw_log(frame, right, lab, lang);
    } else {
        let [left, right] =
            Layout::horizontal([Constraint::Length(36), Constraint::Min(0)]).areas(area);
        draw_left(frame, left, lab, lang, false);
        let tall = area.height >= 30;
        let stock_height = if tall { 10 } else { 8 };
        let [stocks, rest] =
            Layout::vertical([Constraint::Length(stock_height), Constraint::Min(0)]).areas(right);
        draw_stocks(frame, stocks, lab, lang, tall);
        let figures_height = if tall { 12 } else { 9 };
        let [figures, log] =
            Layout::vertical([Constraint::Length(figures_height), Constraint::Min(0)]).areas(rest);
        draw_figures(frame, figures, lab, lang, true);
        draw_log(frame, log, lab, lang);
    }
}

// ---- left column: host, house, verbs ---------------------------------------------------------

fn draw_left(frame: &mut Frame, area: Rect, lab: &FirmLab, lang: Lang, wide: bool) {
    let sim = &lab.sim;
    let host = sim.host();
    let block = block(format!(
        "{} {} · {} {} · {} {}",
        lang.pick("Year", "年"),
        if sim.is_alive() {
            sim.turn()
        } else {
            sim.year()
        },
        lang.pick("mill", "工場"),
        sim.entity_number(),
        lang.pick("age", "経過"),
        sim.entity_age()
    ));
    let inner = block.inner(area);
    frame.render_widget(block, area);
    let width = inner.width as usize;
    let mut lines: Vec<Line> = Vec::new();
    let mut selector = vec![Span::styled(lang.pick("Host ", "体制 "), DIM)];
    for h in Host::ALL {
        let style = if h == host {
            Style::new().fg(Color::Black).bg(Color::Cyan)
        } else {
            Style::new().fg(Color::Cyan)
        };
        selector.push(Span::styled(format!(" {} ", h.index() + 1), style));
    }
    lines.push(Line::from(selector));
    lines.push(Line::from(Span::styled(
        fit(host_name(host, lang), width),
        Style::new().add_modifier(Modifier::BOLD),
    )));
    if wide {
        lines.push(Line::from(Span::styled(
            fit(host_class(host, lang), width),
            DIM,
        )));
    }
    lines.extend(yardstick_lines(lab, lang, width));
    lines.extend(house_lines(lab, lang, width));
    if wide {
        lines.extend(wrapped(host_loop(host, lang), width, DIM));
    }
    lines.extend(verb_lines(lab, lang, width));
    lines.extend(detail_lines(lab, lang, width, wide));
    frame.render_widget(Paragraph::new(lines), inner);
}

fn yardstick_lines(lab: &FirmLab, lang: Lang, width: usize) -> Vec<Line<'static>> {
    let sim = &lab.sim;
    let values: Vec<String> = sim
        .yardstick()
        .into_iter()
        .map(|(f, v)| {
            format!(
                "{} {}",
                figure_label(sim.host(), f, lang),
                figure_value(f, v, lang)
            )
        })
        .collect();
    let mut lines = wrapped(
        &format!(
            "{}: {}",
            lang.pick("Yardstick", "物差し"),
            yardstick_name(sim.host(), lang)
        ),
        width,
        Style::new().fg(Color::Yellow),
    );
    lines.extend(wrapped(&values.join(" · "), width, Style::new()));
    lines
}

fn house_lines(lab: &FirmLab, lang: Lang, width: usize) -> Vec<Line<'static>> {
    let sim = &lab.sim;
    let mut lines = Vec::new();
    let house = format!(
        "{} {:.0} = {} {:.0} + {} {:.0}",
        lang.pick("House", "家"),
        sim.house_capital(),
        lang.pick("entity", "法人"),
        sim.entity_equity(),
        lang.pick("kept", "保全"),
        sim.kept()
    );
    if !sim.is_alive() {
        let (cause, year) = sim
            .ended()
            .unwrap_or((histsim_core::lab::firm::EndCause::Bankruptcy, 0));
        lines.extend(wrapped(
            &format!(
                "{} {}: {}. {}",
                lang.pick("ENTITY ENDED, year", "法人終了 年"),
                year,
                cause_name(cause, lang),
                cause_keeps(cause, lang)
            ),
            width,
            Style::new().fg(Color::Red),
        ));
        let (text, color) = if sim.is_house_alive() {
            (
                lang.pick(
                    "The house lives on: press f to refound.",
                    "家は存続する: f で再設立。",
                ),
                Color::Green,
            )
        } else {
            (
                lang.pick(
                    "THE HOUSE HAS ENDED (no capital). r restarts.",
                    "家は終わった(資本なし)。r で最初から。",
                ),
                Color::Red,
            )
        };
        lines.extend(wrapped(
            text,
            width,
            Style::new().fg(color).add_modifier(Modifier::BOLD),
        ));
    }
    lines.push(Line::from(Span::styled(
        fit(&house, width),
        Style::new().fg(Color::Green),
    )));
    lines
}

fn verb_tag(verb: Verb) -> String {
    let parts: Vec<String> = verb
        .requirements()
        .iter()
        .filter(|r| r.spend > 1e-9)
        .map(|r| {
            let letter = &stock_symbol(r.stock)[2..];
            if r.stock == Stock::Liquidity {
                format!("{letter}{:.0}", r.spend * 100.0)
            } else {
                format!(
                    "{letter}{}",
                    format!("{:.2}", r.spend).trim_start_matches('0')
                )
            }
        })
        .collect();
    parts.join(" ")
}

fn verb_lines(lab: &FirmLab, lang: Lang, width: usize) -> Vec<Line<'static>> {
    let list = lab.sim.verb_list();
    let mut lines = Vec::new();
    let mut separator = false;
    for (i, (verb, state)) in list.iter().enumerate() {
        if matches!(state, Err(histsim_core::lab::firm::Blocked::Absent(_))) && !separator {
            separator = true;
            lines.push(Line::from(Span::styled(
                pad(
                    &format!(
                        "-- {} --",
                        lang.pick("Not in this host", "この体制にない動詞")
                    ),
                    width,
                ),
                DIM,
            )));
        }
        let selected = i == lab.cursor;
        let marker = if selected { "▶" } else { " " };
        let tag = match state {
            Ok(()) => verb_tag(*verb),
            Err(histsim_core::lab::firm::Blocked::Short(s)) => format!("✗{}", stock_symbol(*s)),
            Err(histsim_core::lab::firm::Blocked::Already) => "✓".to_string(),
            Err(histsim_core::lab::firm::Blocked::Absent(_)) => "—".to_string(),
            Err(_) => "✗".to_string(),
        };
        let tag_width = text_width(&tag).max(5);
        let name = pad(verb_name(*verb, lang), width.saturating_sub(tag_width + 2));
        let style = match state {
            Ok(()) => Style::new(),
            Err(_) => DIM,
        };
        let style = if selected {
            style.add_modifier(Modifier::BOLD).fg(Color::Cyan)
        } else {
            style
        };
        lines.push(Line::from(vec![
            Span::styled(format!("{marker} {name}"), style),
            Span::styled(
                tag,
                if state.is_ok() {
                    Style::new().fg(Color::Green)
                } else {
                    Style::new().fg(Color::Red)
                },
            ),
        ]));
    }
    lines
}

fn detail_lines(lab: &FirmLab, lang: Lang, width: usize, wide: bool) -> Vec<Line<'static>> {
    let sim = &lab.sim;
    let mut lines = Vec::new();
    let Some(verb) = lab.selected_verb() else {
        return lines;
    };
    if wide {
        lines.push(Line::from(Span::styled(
            pad(&format!("-- {} --", verb_name(verb, lang)), width),
            DIM,
        )));
    }
    lines.extend(wrapped(verb_desc(verb, lang), width, Style::new()));
    let needs: Vec<String> = verb
        .requirements()
        .iter()
        .map(|r| {
            let value = if r.stock == Stock::Liquidity {
                format!("{:.0}", r.need * 100.0)
            } else {
                format!("{:.2}", r.need)
            };
            format!("{}≥{}", stock_symbol(r.stock), value)
        })
        .collect();
    if sim
        .verb_list()
        .iter()
        .any(|(v, s)| *v == verb && !matches!(s, Err(histsim_core::lab::firm::Blocked::Absent(_))))
    {
        lines.push(Line::from(Span::styled(
            fit(
                &format!("{}: {}", lang.pick("Needs", "必要"), needs.join(" ")),
                width,
            ),
            DIM,
        )));
    }
    if let Some(Notice::Refused(v, blocked)) = lab.notice
        && v == verb
    {
        lines.extend(wrapped(
            &blocked_text(sim.host(), blocked, lang),
            width,
            Style::new().fg(Color::Red),
        ));
    } else if let Some((_, Err(blocked))) = sim.verb_list().into_iter().find(|(v, _)| *v == verb) {
        let text = match blocked {
            histsim_core::lab::firm::Blocked::Absent(a) => absence_text(a, lang).to_string(),
            other => blocked_text(sim.host(), other, lang),
        };
        lines.extend(wrapped(&text, width, Style::new().fg(Color::Red)));
    }
    if let Some(Notice::Refound(_)) = lab.notice {
        lines.extend(wrapped(
            lang.pick("Cannot refound now.", "今は再設立できない。"),
            width,
            Style::new().fg(Color::Red),
        ));
    }
    lines
}

// ---- stocks ----------------------------------------------------------------------------------

fn draw_stocks(frame: &mut Frame, area: Rect, lab: &FirmLab, lang: Lang, bordered: bool) {
    let sim = &lab.sim;
    let host = sim.host();
    let inner = if bordered {
        let block = block(lang.pick("Stocks", "ストック").to_string());
        let inner = block.inner(area);
        frame.render_widget(block, area);
        inner
    } else {
        area
    };
    let width = inner.width as usize;
    let binding = sim.binding();
    let label_width = 23.min(width.saturating_sub(12));
    let bar_width = width.saturating_sub(label_width + 9).clamp(3, 14);
    let mut lines: Vec<Line> = Vec::new();
    for stock in Stock::ALL {
        let value = sim.stock(stock);
        let is_binding = sim.is_alive() && stock == binding.stock;
        let name = pad(
            &format!("{} {}", stock_symbol(stock), stock_label(host, stock, lang)),
            label_width,
        );
        let name_style = if is_binding {
            Style::new().fg(Color::Black).bg(Color::Yellow)
        } else {
            Style::new()
        };
        let marker = if is_binding { "▶" } else { " " };
        lines.push(Line::from(vec![
            Span::styled(marker, Style::new().fg(Color::Yellow)),
            Span::styled(name, name_style),
            Span::raw(" "),
            bar(value.min(1.0), bar_width, stock_color(value)),
            Span::raw(format!(" {value:>4.2}")),
        ]));
    }
    if sim.is_alive() {
        lines.extend(binding_lines(lab, &binding, lang, width));
    }
    frame.render_widget(Paragraph::new(lines), inner);
}

fn binding_lines(lab: &FirmLab, binding: &Binding, lang: Lang, width: usize) -> Vec<Line<'static>> {
    let host = lab.sim.host();
    let stock = stock_label(host, binding.stock, lang);
    let text = if binding.blocked.is_empty() {
        let verb = binding.limiting.map_or("", |v| verb_name(v, lang));
        match lang {
            Lang::En => format!(
                "Binding: {stock}. Nothing blocked yet; closest to blocking \"{verb}\" ({:.0}% above its need).",
                binding.slack * 100.0
            ),
            Lang::Ja => format!(
                "拘束: {stock}。まだ塞がれた動詞はない。「{verb}」の必要量まで余裕{:.0}%。",
                binding.slack * 100.0
            ),
        }
    } else {
        let names: Vec<&str> = binding
            .blocked
            .iter()
            .map(|v| verb_name(*v, lang))
            .collect();
        match lang {
            Lang::En => format!(
                "Binding: {stock}. Too low for {} of the open verbs: {}.",
                names.len(),
                names.join(", ")
            ),
            Lang::Ja => format!(
                "拘束: {stock}。不足で使えない動詞が{}つ: {}。",
                names.len(),
                names.join("、")
            ),
        }
    };
    wrapped(&text, width, Style::new().fg(Color::Yellow))
}

// ---- figures: causes of the numbers ----------------------------------------------------------

fn draw_figures(frame: &mut Frame, area: Rect, lab: &FirmLab, lang: Lang, compact: bool) {
    let sim = &lab.sim;
    let host = sim.host();
    let block = block(
        lang.pick("Why: last year's figures", "原因: 昨年の数字")
            .to_string(),
    );
    let inner = block.inner(area);
    frame.render_widget(block, area);
    let width = inner.width as usize;
    let mut cells: Vec<(String, String, Color)> = Vec::new();
    for (figure, value) in sim.figures() {
        let color = match figure {
            Figure::Profit | Figure::FulfilmentPct => {
                if *value < 0.0 || (*figure == Figure::FulfilmentPct && *value < 95.0) {
                    Color::Red
                } else {
                    Color::Green
                }
            }
            _ => Color::Reset,
        };
        cells.push((
            figure_label(host, *figure, lang).to_string(),
            figure_value(*figure, *value, lang),
            color,
        ));
    }
    for (figure, value) in sim.state_figures() {
        cells.push((
            figure_label(host, figure, lang).to_string(),
            figure_value(figure, value, lang),
            Color::Cyan,
        ));
    }
    let columns = if compact || width >= 40 { 2 } else { 1 };
    let cell_width = width / columns;
    let mut lines: Vec<Line> = Vec::new();
    for row in cells.chunks(columns) {
        let mut spans = Vec::new();
        for (label, value, color) in row {
            let label_w = cell_width.saturating_sub(text_width(value) + 3);
            spans.push(Span::styled(pad(label, label_w), DIM));
            spans.push(Span::styled(format!("{value}  "), Style::new().fg(*color)));
        }
        lines.push(Line::from(spans));
    }
    if lines.is_empty() {
        lines.extend(wrapped(
            lang.pick(
                "Press Space to run the first year; every figure then shows its cause.",
                "Space で最初の1年を進めると、各数字の原因が出る。",
            ),
            width,
            DIM,
        ));
    }
    if !sim.risks().is_empty() {
        let risks: Vec<String> = sim
            .risks()
            .iter()
            .filter(|(_, p)| *p > 0.0)
            .map(|(r, p)| format!("{} {:.0}%", risk_label(*r, lang), p * 100.0))
            .collect();
        lines.extend(wrapped(
            &format!(
                "{}: {}",
                lang.pick("Risks rolled", "判定したリスク"),
                risks.join(", ")
            ),
            width,
            Style::new().fg(Color::Magenta),
        ));
    }
    frame.render_widget(Paragraph::new(lines), inner);
}

// ---- log -------------------------------------------------------------------------------------

fn draw_log(frame: &mut Frame, area: Rect, lab: &FirmLab, lang: Lang) {
    let sim = &lab.sim;
    let block = block(lang.pick("Year log", "年次ログ").to_string());
    let inner = block.inner(area);
    frame.render_widget(block, area);
    let width = inner.width as usize;
    let height = inner.height as usize;
    let mut lines: Vec<Line> = Vec::new();
    let total = sim.log().len();
    let newest_first = sim.log().iter().rev().skip(lab.log_scroll.min(total));
    for event in newest_first {
        let text = event_text(event, lang);
        let style = event_style(&text, event);
        let prefix = format!("{} {:>2} ", lang.pick("Y", "年"), event.year);
        let wrapped_text = wrap(&text, width.saturating_sub(text_width(&prefix)));
        for (i, part) in wrapped_text.into_iter().enumerate() {
            let lead = if i == 0 {
                prefix.clone()
            } else {
                " ".repeat(text_width(&prefix))
            };
            lines.push(Line::from(vec![
                Span::styled(lead, DIM),
                Span::styled(part, style),
            ]));
        }
        if lines.len() >= height {
            break;
        }
    }
    if lines.is_empty() {
        lines.extend(wrapped(
            lang.pick(
                "Nothing has happened yet. Choose a verb with ↑↓ and Enter, then press Space.",
                "まだ何も起きていない。↑↓とEnterで動詞を選び、Spaceで年を進める。",
            ),
            width,
            DIM,
        ));
    }
    lines.truncate(height);
    frame.render_widget(Paragraph::new(lines), inner);
}

fn event_style(_text: &str, event: &histsim_core::lab::firm::Event) -> Style {
    use histsim_core::lab::firm::EventKind::*;
    match event.kind {
        Ended(_) | HouseEnded | PadCaught | Strike | Antitrust | PatronFell | FactionFell => {
            Style::new().fg(Color::Red)
        }
        Refounded { .. } | LobbyWon | DiversifyWon | TargetMet { .. } | FarmWon => {
            Style::new().fg(Color::Green)
        }
        Did(_) => Style::new().fg(Color::Cyan),
        _ => Style::new(),
    }
}

// ---- comparison ------------------------------------------------------------------------------

fn draw_compare(frame: &mut Frame, area: Rect, lab: &FirmLab, lang: Lang) {
    let block = block(format!(
        "{} · {} {} · {} {}",
        lang.pick("Same plant, five games", "同じ工場、5つのゲーム"),
        lang.pick("seed", "シード"),
        lab.seed,
        COMPARE_YEARS,
        lang.pick("years, default policy", "年、既定の方針")
    ));
    let inner = block.inner(area);
    frame.render_widget(block, area);
    let width = inner.width as usize;
    let mut lines: Vec<Line> = wrapped(
        lang.pick(
            "Identical mill, identical world shocks (demand, harvest, deliveries, political draws); only the host differs. Default policy: accept the target; bid for the farm; pay the patron when favour is low; otherwise nothing.",
            "同じ工場、同じ世界の衝撃(需要、収穫、配送、政治の抽選)。違うのはホスト体制だけ。既定の方針: 目標を受諾、請負に入札、寵が低ければ上納、それ以外は何もしない。",
        ),
        width,
        DIM,
    );
    lines.push(Line::default());
    let name_w = if lang == Lang::Ja { 25 } else { 21 };
    let cause_w = if lang == Lang::Ja { 17 } else { 23 };
    let header = format!(
        "{}{}{}{}{}{}",
        pad(lang.pick("Host", "体制"), name_w),
        pad(lang.pick("Years", "存続"), 6),
        pad(lang.pick("End cause", "終了原因"), cause_w),
        pad(lang.pick("Capital", "資本"), 8),
        pad(lang.pick("House", "家"), 7),
        lang.pick("Binding", "拘束")
    );
    lines.push(Line::from(Span::styled(
        fit(&header, width),
        Style::new().add_modifier(Modifier::BOLD),
    )));
    for s in &lab.comparison {
        let cause = s
            .end_cause
            .map_or(lang.pick("(survived)", "(存続)"), |c| cause_name(c, lang));
        let row = format!(
            "{}{}{}{}{}{} {}",
            pad(host_short(s.host, lang), name_w),
            pad(&s.years_survived.to_string(), 6),
            pad(cause, cause_w),
            pad(&format!("{:.0}", s.house_capital), 8),
            pad(
                if s.house_alive {
                    lang.pick("alive", "存続")
                } else {
                    lang.pick("ended", "終了")
                },
                7
            ),
            stock_symbol(s.binding),
            stock_short(s.binding, lang)
        );
        let color = if s.house_alive {
            Color::Reset
        } else {
            Color::Red
        };
        lines.push(Line::from(Span::styled(
            fit(&row, width),
            Style::new().fg(color),
        )));
    }
    lines.push(Line::default());
    lines.extend(wrapped(
        lang.pick(
            "Press c to go back, or 1-5 to play one of these hosts yourself.",
            "c で戻る。1-5 でいずれかの体制を自分で遊ぶ。",
        ),
        width,
        DIM,
    ));
    frame.render_widget(Paragraph::new(lines), inner);
}
