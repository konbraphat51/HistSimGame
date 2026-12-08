//! Overview screen: region table with bars, inputs or "why here?" panel, and the event log.

use histsim_core::lab::divergence::{Milestone, REGION_COUNT, REGIONS, Topology, explain};
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Cell, Paragraph, Row, Table, TableState, Wrap};

use super::DivergenceLab;
use super::format;
use crate::i18n::Lang;
use crate::widgets::{bar, labeled};

const FLAG_LETTERS: [char; 6] = ['F', 'H', 'C', 'S', 'W', 'M'];

pub(super) fn draw(lab: &DivergenceLab, frame: &mut Frame, area: Rect, lang: Lang) {
    if area.width >= 100 {
        let [left, right] =
            Layout::horizontal([Constraint::Percentage(58), Constraint::Percentage(42)])
                .areas(area);
        draw_table(lab, frame, left, lang);
        draw_side(lab, frame, right, lang);
    } else if area.width >= 72 {
        let [left, right] =
            Layout::horizontal([Constraint::Length(46), Constraint::Min(0)]).areas(area);
        draw_table(lab, frame, left, lang);
        draw_side(lab, frame, right, lang);
    } else {
        draw_table(lab, frame, area, lang);
    }
}

fn draw_table(lab: &DivergenceLab, frame: &mut Frame, area: Rect, lang: Lang) {
    let sim = &lab.sim;
    let max_pop = (0..REGION_COUNT)
        .map(|i| sim.state(i).pop)
        .fold(1.0, f64::max);
    let max_complexity = (0..REGION_COUNT)
        .map(|i| sim.state(i).complexity())
        .fold(1.0, f64::max);
    let bar_width = if area.width >= 60 { 10 } else { 4 };
    let rows: Vec<Row> = (0..REGION_COUNT)
        .map(|i| {
            let state = sim.state(i);
            Row::new(vec![
                Cell::from(format::region_name(lang, i)),
                Cell::from(Line::from(bar(
                    state.pop / max_pop,
                    bar_width,
                    Color::Green,
                ))),
                Cell::from(format::compact_population(state.pop)),
                Cell::from(Line::from(bar(
                    state.complexity() / max_complexity,
                    bar_width,
                    Color::Yellow,
                ))),
                Cell::from(flag_line(lab, i)),
            ])
        })
        .collect();
    let widths = [
        Constraint::Min(10),
        Constraint::Length(bar_width as u16),
        Constraint::Length(6),
        Constraint::Length(bar_width as u16),
        Constraint::Length(6),
    ];
    let header = Row::new(vec![
        lang.pick("Region", "地域"),
        lang.pick("Pop.", "人口"),
        "",
        lang.pick("Cplx", "複雑"),
        "FHCSWM",
    ])
    .style(Style::new().fg(Color::DarkGray));
    let table = Table::new(rows, widths)
        .header(header)
        .column_spacing(1)
        .row_highlight_style(
            Style::new()
                .bg(Color::DarkGray)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol("▶")
        .block(Block::bordered().title(lang.pick(" Regions ", " 地域 ")));
    let mut state = TableState::default().with_selected(Some(lab.selected));
    frame.render_stateful_widget(table, area, &mut state);
}

fn flag_line(lab: &DivergenceLab, region: usize) -> Line<'static> {
    let spans = Milestone::ALL
        .iter()
        .zip(FLAG_LETTERS)
        .map(
            |(&milestone, letter)| match lab.sim.reach(region, milestone) {
                Some(_) if lab.sim.first_mover(milestone) == Some(region) => Span::styled(
                    letter.to_string(),
                    Style::new().fg(Color::Yellow).add_modifier(Modifier::BOLD),
                ),
                Some(_) => Span::styled(letter.to_string(), Style::new().fg(Color::Green)),
                None => Span::styled("·", Style::new().fg(Color::DarkGray)),
            },
        )
        .collect::<Vec<_>>();
    Line::from(spans)
}

fn draw_side(lab: &DivergenceLab, frame: &mut Frame, area: Rect, lang: Lang) {
    let top_height = if lab.show_why {
        area.height * 3 / 5
    } else {
        area.height / 2
    };
    let [top, bottom] =
        Layout::vertical([Constraint::Length(top_height), Constraint::Min(0)]).areas(area);
    if lab.show_why {
        draw_why(lab, frame, top, lang);
    } else {
        draw_inputs(lab, frame, top, lang);
    }
    draw_log(lab, frame, bottom, lang);
}

fn draw_why(lab: &DivergenceLab, frame: &mut Frame, area: Rect, lang: Lang) {
    let report = explain(&lab.sim, lab.selected, lab.metric());
    let mut lines = format::why_lines(lang, &report);
    lines.push(Line::styled(
        lang.pick("←→ choose metric, w: inputs", "←→ 指標を選択、w: 入力値"),
        Style::new().fg(Color::DarkGray),
    ));
    let block = Block::bordered().title(lang.pick(" Why here? ", " なぜここか "));
    frame.render_widget(
        Paragraph::new(lines).wrap(Wrap { trim: true }).block(block),
        area,
    );
}

fn draw_inputs(lab: &DivergenceLab, frame: &mut Frame, area: Rect, lang: Lang) {
    let index = lab.selected;
    let region = &REGIONS[index];
    let env = lab.sim.env(index);
    let state = lab.sim.state(index);
    let neighbors: Vec<&str> = Topology::shared()
        .neighbors(index)
        .iter()
        .map(|&j| REGIONS[j].code)
        .collect();
    let lines = vec![
        Line::styled(
            format::region_name(lang, index),
            Style::new().fg(Color::Cyan).add_modifier(Modifier::BOLD),
        ),
        labeled(
            lang.pick("Area / arable", "面積 / 耕作適地"),
            format!("{:.1}M km² / {:.0}%", region.area, region.arable * 100.0),
        ),
        labeled(
            lang.pick("NPP (this seed) / aridity", "生産力(今回) / 乾燥度"),
            format!("{:.2} / {:.2}", env.npp, region.aridity),
        ),
        labeled(
            lang.pick("Rivers / coast / disease", "河川 / 海岸 / 疾病"),
            format!(
                "{:.2} / {:.2} / {:.2}",
                region.water, region.coast, region.disease
            ),
        ),
        labeled(
            lang.pick("Ores / E-W axis", "鉱石 / 東西軸"),
            format!("{:.2} / {:.2}", region.ores, region.ew_axis),
        ),
        labeled(
            lang.pick("Grasses / crops / mammals", "イネ科 / 作物 / 大型獣"),
            format!(
                "{}→{} / {}→{} / {}→{}",
                region.grasses, env.grasses, region.crops, env.crops, region.mammals, env.mammals
            ),
        ),
        labeled(lang.pick("Linked to", "隣接"), neighbors.join(" ")),
        labeled(
            lang.pick("Farming / herding", "農耕 / 牧畜"),
            format!("{:.2} / {:.2}", state.agri, state.herd),
        ),
        labeled(
            lang.pick("Knowledge / organization", "知識 / 組織"),
            format!("{:.2} / {:.2}", state.tech, state.org),
        ),
        Line::styled(
            lang.pick(
                "F farm H herd C cities S state W write M metal (yellow = first)",
                "F農耕 H牧畜 C都市 S国家 W文字 M冶金（黄=世界初）",
            ),
            Style::new().fg(Color::DarkGray),
        ),
    ];
    let block = Block::bordered().title(lang.pick(" Physical inputs ", " 物理的な入力 "));
    frame.render_widget(
        Paragraph::new(lines).wrap(Wrap { trim: true }).block(block),
        area,
    );
}

fn draw_log(lab: &DivergenceLab, frame: &mut Frame, area: Rect, lang: Lang) {
    let capacity = area.height.saturating_sub(2) as usize;
    let mut lines: Vec<Line> = lab
        .sim
        .events()
        .iter()
        .filter(|event| format::is_log_worthy(event))
        .rev()
        .take(capacity)
        .map(|event| format::event_line(lang, event))
        .collect();
    lines.reverse();
    if lines.is_empty() {
        lines.push(Line::styled(
            lang.pick(
                "Press Space to advance 100 years.",
                "Spaceで100年進めます。",
            ),
            Style::new().fg(Color::DarkGray),
        ));
    }
    let block = Block::bordered().title(lang.pick(" Event log ", " 出来事 "));
    frame.render_widget(Paragraph::new(lines).block(block), area);
}
