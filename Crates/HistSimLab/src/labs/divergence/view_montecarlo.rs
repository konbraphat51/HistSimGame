//! Monte Carlo screen: per-metric winner histograms over many seeds, with this run's winner marked.

use histsim_core::lab::divergence::{Metric, MonteCarloReport, REGION_COUNT, REGIONS};
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Paragraph};

use super::DivergenceLab;
use super::format;
use crate::i18n::Lang;
use crate::widgets::bar;

pub(super) fn draw(lab: &DivergenceLab, frame: &mut Frame, area: Rect, lang: Lang) {
    let Some(report) = &lab.report else {
        let text = lang.pick(
            "No Monte Carlo yet. Press m to run 200 seeds and see who leads how often.",
            "モンテカルロはまだです。mで200シードを実行し、誰がどれだけ先行するかを見ます。",
        );
        let block = Block::bordered().title(lang.pick(" Monte Carlo ", " モンテカルロ "));
        frame.render_widget(Paragraph::new(text).block(block), area);
        return;
    };
    if area.width >= 100 {
        let [left, right] =
            Layout::horizontal([Constraint::Percentage(50), Constraint::Percentage(50)])
                .areas(area);
        draw_metric_list(lab, report, frame, left, lang);
        draw_histogram(lab, report, frame, right, lang);
    } else {
        let [top, bottom] =
            Layout::vertical([Constraint::Length(11), Constraint::Min(0)]).areas(area);
        draw_metric_list(lab, report, frame, top, lang);
        draw_histogram(lab, report, frame, bottom, lang);
    }
}

fn draw_metric_list(
    lab: &DivergenceLab,
    report: &MonteCarloReport,
    frame: &mut Frame,
    area: Rect,
    lang: Lang,
) {
    let lines: Vec<Line> = Metric::ALL
        .iter()
        .enumerate()
        .map(|(index, &metric)| {
            let top: Vec<String> = report
                .ranked(metric)
                .iter()
                .take(3)
                .map(|&(region, share)| format!("{} {:.0}%", REGIONS[region].code, share * 100.0))
                .collect();
            let selected = index == lab.metric;
            let style = if selected {
                Style::new()
                    .bg(Color::DarkGray)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::new()
            };
            Line::styled(
                format!(
                    "{}{} H={:.1} {}",
                    if selected { "▶" } else { " " },
                    format::pad_to_width(&format::metric_name(lang, metric), 22),
                    report.entropy_bits(metric),
                    top.join(" ")
                ),
                style,
            )
        })
        .collect();
    let title = format!(
        "{} {} {} ",
        lang.pick(" Monte Carlo:", " モンテカルロ:"),
        report.runs,
        lang.pick(
            "seeds (H = entropy in bits)",
            "シード（H = エントロピー bit）"
        )
    );
    frame.render_widget(
        Paragraph::new(lines).block(Block::bordered().title(title)),
        area,
    );
}

fn draw_histogram(
    lab: &DivergenceLab,
    report: &MonteCarloReport,
    frame: &mut Frame,
    area: Rect,
    lang: Lang,
) {
    let metric = lab.metric();
    let this_run = lab.sim.outcome(metric);
    let capacity = area.height.saturating_sub(3) as usize;
    let mut rows = report.ranked(metric);
    let mut idle: Vec<usize> = (0..REGION_COUNT)
        .filter(|r| report.count(metric, *r) == 0)
        .collect();
    idle.sort_by_key(|&r| (REGIONS[r].aridity * 100.0) as i64);
    rows.extend(idle.into_iter().map(|r| (r, 0.0)));
    let mut lines: Vec<Line> = rows
        .into_iter()
        .take(capacity)
        .map(|(region, share)| {
            histogram_line(
                lang,
                report.top_share(metric),
                region,
                share,
                this_run == Some(region),
            )
        })
        .collect();
    lines.push(Line::styled(
        format!(
            "{} {:.0}%",
            lang.pick("Never reached in", "どの地域も未到達の割合"),
            report.never_share(metric) * 100.0
        ),
        Style::new().fg(Color::DarkGray),
    ));
    let title = format!(" {} ", format::metric_name(lang, metric));
    frame.render_widget(
        Paragraph::new(lines).block(Block::bordered().title(title)),
        area,
    );
}

fn histogram_line(
    lang: Lang,
    top: f64,
    region: usize,
    share: f64,
    this_run: bool,
) -> Line<'static> {
    let name = format::region_name(lang, region);
    let color = if share == 0.0 {
        Color::DarkGray
    } else {
        Color::Cyan
    };
    let mut spans = vec![
        Span::raw(format!("{} ", REGIONS[region].code)),
        bar(share / top.max(0.01), 24, color),
        Span::raw(format!(" {:>3.0}% {name}", share * 100.0)),
    ];
    if this_run {
        spans.push(Span::styled(
            lang.pick(" ◀ this run", " ◀ 今回の実行"),
            Style::new().fg(Color::Yellow),
        ));
    }
    Line::from(spans)
}
