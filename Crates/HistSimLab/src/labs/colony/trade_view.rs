//! Trade calculator screen: interest on goods in transit, in Earth-time versus the ship clock (Krugman).

use histsim_core::lab::colony::SITES;
use histsim_core::lab::colony::physics::present_value;
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::Line;
use ratatui::widgets::{Block, Paragraph, Wrap};

use super::ColonyLab;
use super::main_view::header_line;
use super::text::{format_multiplier, format_span, pad_cells, site_name};
use crate::i18n::Lang;

/// Draws the trade calculator into `area`.
pub fn draw(lab: &ColonyLab, frame: &mut Frame, area: Rect, lang: Lang) {
    if area.height < 8 || area.width < 40 {
        frame.render_widget(Paragraph::new(header_line(lab, lang)), area);
        return;
    }
    let [header, table, notes] = Layout::vertical([
        Constraint::Length(2),
        Constraint::Length(SITES.len() as u16 + 3),
        Constraint::Min(3),
    ])
    .areas(area);
    draw_header(lab, frame, header, lang);
    draw_table(lab, frame, table, lang);
    draw_notes(lab, frame, notes, lang);
}

fn draw_header(lab: &ColonyLab, frame: &mut Frame, area: Rect, lang: Lang) {
    let lines = vec![
        header_line(lab, lang),
        Line::styled(
            format!(
                " {} {:.1}% [←→]   {} {:.2}c [ ]   {} [↑↓]   t/Enter {}",
                lang.pick("Interest", "金利"),
                lab.trade_rate_percent,
                lang.pick("Ship speed", "船速"),
                lab.world.draft_beta,
                lang.pick("Site", "地点"),
                lang.pick("back", "戻る")
            ),
            Style::new().fg(Color::Cyan),
        ),
    ];
    frame.render_widget(Paragraph::new(lines), area);
}

fn draw_table(lab: &ColonyLab, frame: &mut Frame, area: Rect, lang: Lang) {
    let rate = lab.trade_rate_percent / 100.0;
    let mut lines = vec![Line::styled(
        format!(
            "  {}{}{}{}{}{}{}",
            pad_cells(lang.pick("Site", "地点"), 21, false),
            pad_cells(lang.pick("ly", "光年"), 6, true),
            pad_cells(lang.pick("T Earth", "T 地球"), 8, true),
            pad_cells(lang.pick("t ship", "t 船内"), 8, true),
            pad_cells(lang.pick("e^rT OK", "e^rT 正"), 10, true),
            pad_cells(lang.pick("e^rt BAD", "e^rt 誤"), 10, true),
            pad_cells(lang.pick("info e^rd", "情報e^rd"), 10, true)
        ),
        Style::new().add_modifier(Modifier::BOLD),
    )];
    for (index, site) in SITES.iter().enumerate() {
        let quote = lab.world.quote_to(index, lab.world.draft_beta, rate);
        let style = if index == lab.selected {
            Style::new().fg(Color::Yellow).add_modifier(Modifier::BOLD)
        } else {
            Style::new()
        };
        let marker = if index == lab.selected { "▶" } else { " " };
        lines.push(Line::styled(
            format!(
                "{marker} {}{:>6.2}{}{}{}{}{}",
                pad_cells(site_name(site, lang), 21, false),
                site.distance_ly,
                pad_cells(&format_span(quote.earth_years), 8, true),
                pad_cells(&format_span(quote.ship_years), 8, true),
                pad_cells(&format_multiplier(quote.earth_multiplier), 10, true),
                pad_cells(&format_multiplier(quote.ship_clock_multiplier), 10, true),
                pad_cells(&format_multiplier(quote.information_multiplier), 10, true)
            ),
            style,
        ));
    }
    let title = lang.pick(
        " Landed-cost multiplier of goods in transit ",
        " 輸送中の財の着地コスト倍率 ",
    );
    frame.render_widget(
        Paragraph::new(lines).block(Block::bordered().title(title)),
        area,
    );
}

fn draw_notes(lab: &ColonyLab, frame: &mut Frame, area: Rect, lang: Lang) {
    let rate = lab.trade_rate_percent / 100.0;
    let quote = lab.world.quote_to(lab.selected, lab.world.draft_beta, rate);
    let site = site_name(&SITES[lab.selected], lang);
    let lines = vec![
        Line::from(format!(
            "{site}: {} 100 → {} {:.0} ({}); {} {:.1}",
            lang.pick("goods costing", "原価"),
            lang.pick("must sell for at least", "最低販売価格"),
            100.0 * quote.earth_multiplier,
            lang.pick("Earth-time interest", "地球時間の金利"),
            lang.pick("present value of 100 on arrival", "到着時100の現在価値"),
            present_value(100.0, rate, quote.earth_years)
        )),
        Line::raw(""),
        Line::styled(
            lang.pick(
                "Krugman (1978): planets in one inertial frame must charge interest in common (Earth) time. The ship clock runs slow by gamma, but the owner's money does not.",
                "クルーグマン(1978): 同一慣性系にある惑星同士の交易では、利子は共通の(地球)時間で計算する。船内時計はγ倍遅れるが、所有者の資金は遅れない。",
            ),
            Style::new().fg(Color::Gray),
        ),
        Line::styled(
            lang.pick(
                "Using ship time would let a shipper profit by looping between the planets with no risk (an arbitrage money pump); hence the BAD column is only a trap.",
                "船内時間で計算すると、惑星間を往復するだけで無リスクの裁定利益が得られてしまう。誤の列は罠にすぎない。",
            ),
            Style::new().fg(Color::Gray),
        ),
        Line::styled(
            lang.pick(
                "Information travels at c without mass: only its delay costs interest. Bulk goods rarely pay at these distances.",
                "情報は質量なしでcで届き、遅延分の利子だけがかかる。この距離では嵩張る財はほぼ引き合わない。",
            ),
            Style::new().fg(Color::Gray),
        ),
    ];
    let title = lang.pick(" Reading the table ", " 表の読み方 ");
    frame.render_widget(
        Paragraph::new(lines)
            .wrap(Wrap { trim: true })
            .block(Block::bordered().title(title)),
        area,
    );
}
