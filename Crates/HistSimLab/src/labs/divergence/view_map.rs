//! Map screen: coarse ASCII placement of the regions, colored by complexity, with the selected region's summary.

use histsim_core::lab::divergence::{REGION_COUNT, REGIONS};
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Paragraph};

use super::DivergenceLab;
use super::format;
use crate::i18n::Lang;

const LON_RANGE: (f64, f64) = (-125.0, 150.0);
const LAT_RANGE: (f64, f64) = (60.0, -40.0);
const NUDGES: [(i32, i32); 9] = [
    (0, 0),
    (0, 1),
    (0, -1),
    (4, 0),
    (-4, 0),
    (0, 2),
    (0, -2),
    (4, 1),
    (-4, -1),
];

pub(super) fn draw(lab: &DivergenceLab, frame: &mut Frame, area: Rect, lang: Lang) {
    let [map_area, info_area] =
        Layout::vertical([Constraint::Min(5), Constraint::Length(3)]).areas(area);
    let block = Block::bordered()
        .title(lang.pick(" World map (not to scale) ", " 世界地図（縮尺は概略） "));
    let inner = block.inner(map_area);
    frame.render_widget(block, map_area);
    frame.render_widget(Paragraph::new(map_lines(lab, inner)), inner);
    frame.render_widget(Paragraph::new(info_lines(lab, lang)), info_area);
}

/// Places every three-letter code on a character grid, nudging labels away from collisions.
fn map_lines(lab: &DivergenceLab, inner: Rect) -> Vec<Line<'static>> {
    let (width, height) = (inner.width as usize, inner.height as usize);
    let mut grid: Vec<Vec<Option<(char, Style)>>> = vec![vec![None; width]; height];
    let max_complexity = (0..REGION_COUNT)
        .map(|i| lab.sim.state(i).complexity())
        .fold(1.0, f64::max);
    for (index, region) in REGIONS.iter().enumerate() {
        let x = scale(region.lon, LON_RANGE, width.saturating_sub(3));
        let y = scale(region.lat, LAT_RANGE, height.saturating_sub(1));
        let heat = lab.sim.state(index).complexity() / max_complexity;
        let mut style = Style::new().fg(heat_color(heat));
        if index == lab.selected {
            style = style.add_modifier(Modifier::REVERSED | Modifier::BOLD);
        }
        place_label(&mut grid, (x, y), region.code, style);
    }
    grid.into_iter()
        .map(|row| {
            Line::from(
                row.into_iter()
                    .map(|cell| match cell {
                        Some((c, style)) => Span::styled(c.to_string(), style),
                        None => Span::styled("·", Style::new().fg(Color::Black)),
                    })
                    .collect::<Vec<_>>(),
            )
        })
        .collect()
}

fn scale(value: f64, range: (f64, f64), cells: usize) -> i32 {
    (((value - range.0) / (range.1 - range.0)).clamp(0.0, 1.0) * cells as f64).round() as i32
}

fn place_label(
    grid: &mut [Vec<Option<(char, Style)>>],
    (x, y): (i32, i32),
    code: &str,
    style: Style,
) {
    let height = grid.len() as i32;
    let width = grid.first().map_or(0, Vec::len) as i32;
    for (dx, dy) in NUDGES {
        let (px, py) = (x + dx, y + dy);
        let fits = px >= 0 && py >= 0 && py < height && px + 3 <= width;
        if fits && (0..3).all(|k| grid[py as usize][(px + k) as usize].is_none()) {
            for (k, c) in code.chars().enumerate() {
                grid[py as usize][px as usize + k] = Some((c, style));
            }
            return;
        }
    }
}

fn heat_color(heat: f64) -> Color {
    match heat {
        h if h < 0.2 => Color::DarkGray,
        h if h < 0.4 => Color::Blue,
        h if h < 0.6 => Color::Green,
        h if h < 0.8 => Color::Yellow,
        _ => Color::Red,
    }
}

fn info_lines(lab: &DivergenceLab, lang: Lang) -> Vec<Line<'static>> {
    let index = lab.selected;
    let state = lab.sim.state(index);
    vec![
        Line::styled(
            format!(
                "{}  {} {}  {} {:.2}",
                format::region_name(lang, index),
                lang.pick("pop", "人口"),
                format::compact_population(state.pop),
                lang.pick("complexity", "複雑さ"),
                state.complexity()
            ),
            Style::new().add_modifier(Modifier::BOLD),
        ),
        Line::styled(
            lang.pick(
                "Color = complexity relative to the leader: gray < blue < green < yellow < red. ↑↓ select region.",
                "色 = 首位に対する複雑さ: 灰 < 青 < 緑 < 黄 < 赤。↑↓で地域を選択。",
            ),
            Style::new().fg(Color::DarkGray),
        ),
    ]
}
