//! Charter editor screen: choose clauses before founding and preview rigidity and the voyage.

use histsim_core::lab::colony::{ClauseRow, SITES};
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Paragraph, Wrap};

use super::ColonyLab;
use super::main_view::{header_line, notice_line};
use super::text::{clause_help, clause_name, clause_value, format_span, site_name};
use crate::i18n::Lang;
use crate::widgets::bar;

/// Draws the charter editor into `area`.
pub fn draw(lab: &ColonyLab, frame: &mut Frame, area: Rect, lang: Lang) {
    if area.height < 8 || area.width < 40 {
        frame.render_widget(Paragraph::new(header_line(lab, lang)), area);
        return;
    }
    let [header, notice, body] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Min(4),
    ])
    .areas(area);
    frame.render_widget(Paragraph::new(header_line(lab, lang)), header);
    frame.render_widget(Paragraph::new(notice_line(lab.notice, lang)), notice);
    let left_width = if area.width >= 100 { 62 } else { 42 };
    let [left, right] =
        Layout::horizontal([Constraint::Length(left_width), Constraint::Min(10)]).areas(body);
    draw_rows(lab, frame, left, lang);
    draw_preview(lab, frame, right, lang);
}

fn draw_rows(lab: &ColonyLab, frame: &mut Frame, area: Rect, lang: Lang) {
    let charter = &lab.world.draft_charter;
    let mut lines = vec![Line::styled(
        lang.pick(
            "↑↓ row  ←→ change  [ ] site  n found  c back",
            "↑↓ 行  ←→ 変更  [ ] 建設地  n 建設  c 戻る",
        ),
        Style::new().fg(Color::DarkGray),
    )];
    for (index, row) in ClauseRow::ALL.iter().enumerate() {
        lines.push(row_line(
            index == lab.editor_row,
            clause_name(*row, lang),
            clause_value(charter, *row, lang),
        ));
    }
    lines.push(row_line(
        lab.editor_row == ClauseRow::ALL.len(),
        lang.pick("Ship speed", "船速"),
        format!("{:.2}c", lab.world.draft_beta),
    ));
    lines.push(Line::raw(""));
    let help = match ClauseRow::ALL.get(lab.editor_row) {
        Some(row) => clause_help(*row, lang),
        None => lang.pick(
            "Faster ships shorten the Earth-time trip, but ship-time and Earth-time differ by gamma.",
            "速い船は地球時間の旅を短くするが、船内時間と地球時間はγ倍ずれる。",
        ),
    };
    lines.push(Line::styled(help, Style::new().fg(Color::Gray)));
    let title = lang.pick(" Charter draft (before founding) ", " 憲章草案（建設前） ");
    frame.render_widget(
        Paragraph::new(lines)
            .wrap(Wrap { trim: true })
            .block(Block::bordered().title(title)),
        area,
    );
}

fn row_line(selected: bool, name: &str, value: String) -> Line<'static> {
    let marker = if selected { "▶" } else { " " };
    let style = if selected {
        Style::new().fg(Color::Yellow).add_modifier(Modifier::BOLD)
    } else {
        Style::new()
    };
    Line::styled(format!("{marker} {name:<22} ‹ {value} ›"), style)
}

fn draw_preview(lab: &ColonyLab, frame: &mut Frame, area: Rect, lang: Lang) {
    let site = &SITES[lab.selected];
    let quote = lab.world.quote_to(lab.selected, lab.world.draft_beta, 0.0);
    let rigidity = lab.world.draft_charter.rigidity_breakdown();
    let mut lines = vec![
        Line::styled(
            format!(
                "{} [ ]: {} ({:.2} {})",
                lang.pick("Target site", "建設地"),
                site_name(site, lang),
                site.distance_ly.max(0.0),
                lang.pick("ly", "光年")
            ),
            Style::new().add_modifier(Modifier::BOLD),
        ),
        Line::from(format!(
            "{}: {} / {}: {} / γ {:.4}",
            lang.pick("Earth-time trip", "地球時間の旅"),
            format_span(quote.earth_years),
            lang.pick("ship-time", "船内時間"),
            format_span(quote.ship_years),
            quote.gamma
        )),
        Line::from(format!(
            "{} {:.1}; {} {:.1}",
            lang.pick("Landfall", "着陸"),
            lab.world.year + quote.earth_years,
            lang.pick("news reaches home", "報せが届く"),
            lab.world.year + quote.earth_years + site.distance_ly
        )),
        Line::raw(""),
        Line::styled(
            lang.pick(
                "Charter rigidity (cannot adapt locally)",
                "憲章の硬直度（現地で適応できない度合い）",
            ),
            Style::new().add_modifier(Modifier::BOLD),
        ),
    ];
    let parts = [
        (
            lang.pick("legislature", "立法権"),
            rigidity.legislature,
            0.30,
        ),
        (lang.pick("emergency", "非常権限"), rigidity.emergency, 0.20),
        (lang.pick("amendment", "改正規則"), rigidity.amendment, 0.20),
        (lang.pick("governor", "総督選任"), rigidity.governor, 0.15),
        (lang.pick("exit", "離脱条項"), rigidity.exit, 0.15),
    ];
    for (name, value, weight) in parts {
        lines.push(Line::from(vec![
            Span::raw(format!("{name:<11}")),
            bar(value / weight, 8, Color::Red),
            Span::raw(format!(" {value:.2}/{weight:.2}")),
        ]));
    }
    lines.push(Line::from(format!(
        "{}: {:.2}  → {} {:.2} {}",
        lang.pick("Total", "合計"),
        rigidity.total(),
        lang.pick("adds", "自治要求に"),
        0.30 * rigidity.total(),
        lang.pick("to autonomy demand", "を加算")
    )));
    let title = lang.pick(" Preview ", " プレビュー ");
    frame.render_widget(
        Paragraph::new(lines)
            .wrap(Wrap { trim: true })
            .block(Block::bordered().title(title)),
        area,
    );
}
