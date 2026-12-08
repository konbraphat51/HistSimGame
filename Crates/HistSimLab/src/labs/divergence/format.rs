//! English/Japanese text of the divergence lab: names, event lines and the "why here?" explanation.

use histsim_core::lab::divergence::sim::{START_YEAR, STEP_YEARS};
use histsim_core::lab::divergence::{
    Event, EventKind, Metric, Milestone, Origin, REGIONS, WhyLine, WhyReport, WhyStatus,
};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};

use crate::i18n::Lang;

/// Formats a calendar year (negative = BC).
pub fn year_text(lang: Lang, year: i32) -> String {
    match (lang, year < 0) {
        (Lang::En, true) => format!("{} BC", -year),
        (Lang::En, false) => format!("AD {year}"),
        (Lang::Ja, true) => format!("紀元前{}年", -year),
        (Lang::Ja, false) => format!("西暦{year}年"),
    }
}

/// Calendar year at the end of simulation step `step`.
pub fn year_of_step(step: u32) -> i32 {
    START_YEAR + STEP_YEARS * step as i32
}

/// Localized region name.
pub fn region_name(lang: Lang, region: usize) -> &'static str {
    lang.pick(REGIONS[region].name_en, REGIONS[region].name_ja)
}

/// Localized milestone name.
pub fn milestone_name(lang: Lang, milestone: Milestone) -> &'static str {
    match milestone {
        Milestone::Farming => lang.pick("Farming", "農耕"),
        Milestone::Herding => lang.pick("Herding", "牧畜"),
        Milestone::Cities => lang.pick("Cities", "都市"),
        Milestone::State => lang.pick("State", "国家"),
        Milestone::Writing => lang.pick("Writing", "文字"),
        Milestone::Metallurgy => lang.pick("Metallurgy", "冶金"),
    }
}

/// Localized metric name.
pub fn metric_name(lang: Lang, metric: Metric) -> String {
    match metric {
        Metric::First(milestone) => format!(
            "{} {}",
            lang.pick("First", "最初の"),
            milestone_name(lang, milestone)
        ),
        Metric::LeaderAtEnd => lang
            .pick("Leader at AD 1500", "1500年時点の首位")
            .to_string(),
        Metric::LeaderMostSteps => lang.pick("Longest lead", "首位が最長").to_string(),
    }
}

fn milestone_phrase(lang: Lang, milestone: Milestone) -> &'static str {
    match milestone {
        Milestone::Farming => lang.pick("begins farming", "農耕を始める"),
        Milestone::Herding => lang.pick("begins herding", "牧畜を始める"),
        Milestone::Cities => lang.pick("grows its first cities", "最初の都市が成長する"),
        Milestone::State => lang.pick("forms a state", "国家が成立する"),
        Milestone::Writing => lang.pick("adopts writing", "文字を使い始める"),
        Milestone::Metallurgy => lang.pick("adopts metallurgy", "冶金を始める"),
    }
}

/// Short description of how a milestone was reached.
pub fn origin_text(lang: Lang, origin: Origin) -> String {
    match origin {
        Origin::Local => lang.pick("local invention", "独自の発明").to_string(),
        Origin::Diffused { from } => format!(
            "{} {}",
            lang.pick("diffused from", "伝播元:"),
            region_name(lang, from)
        ),
        Origin::Threshold => lang.pick("threshold crossed", "閾値を超えた").to_string(),
    }
}

/// Whether an event is important enough for the log.
pub fn is_log_worthy(event: &Event) -> bool {
    match event.kind {
        EventKind::Reached { .. } | EventKind::Collapse => true,
        EventKind::Climate(severity) | EventKind::Epidemic(severity) => severity >= 0.2,
        EventKind::SkillLoss => false,
    }
}

/// One event-log line.
pub fn event_line(lang: Lang, event: &Event) -> Line<'static> {
    let year = year_text(lang, year_of_step(event.step));
    let region = region_name(lang, event.region);
    let (text, color) = match event.kind {
        EventKind::Reached {
            milestone,
            origin,
            first,
        } => {
            let mut text = format!(
                "{region} {} ({})",
                milestone_phrase(lang, milestone),
                origin_text(lang, origin)
            );
            if first {
                text.push_str(lang.pick(" — FIRST", " — 世界初"));
            }
            (text, if first { Color::Yellow } else { Color::Green })
        }
        EventKind::Climate(severity) => (
            format!(
                "{region} {} {severity:.2}",
                lang.pick("climate shock", "気候ショック")
            ),
            Color::Blue,
        ),
        EventKind::Epidemic(severity) => (
            format!("{region} {} {severity:.2}", lang.pick("epidemic", "疫病")),
            Color::Red,
        ),
        EventKind::Collapse => (
            format!(
                "{region} {}",
                lang.pick("organization collapses", "統治組織が崩壊")
            ),
            Color::Magenta,
        ),
        EventKind::SkillLoss => (region.to_string(), Color::DarkGray),
    };
    Line::from(vec![
        Span::styled(format!("{year:>9} "), Style::new().fg(Color::DarkGray)),
        Span::styled(text, Style::new().fg(color)),
    ])
}

/// Labels of the four hazard factors, specific to each milestone: (species, population, connectivity, environment).
fn factor_labels(lang: Lang, metric: Metric) -> [&'static str; 4] {
    match metric {
        Metric::First(Milestone::Farming) => [
            lang.pick(
                "Crop candidates (grass + 1/2 other)",
                "作物候補（イネ科＋その他の半分）",
            ),
            lang.pick("Population scale factor", "人口規模の係数"),
            lang.pick("Connectivity N_eff/N factor", "接続性 N_eff/N の係数"),
            lang.pick("Pressure x farmable land", "人口圧 × 耕作可能地"),
        ],
        Metric::First(Milestone::Herding) => [
            lang.pick("Large-mammal candidates", "大型哺乳類の候補"),
            lang.pick("Population scale factor", "人口規模の係数"),
            lang.pick("Connectivity N_eff/N factor", "接続性 N_eff/N の係数"),
            lang.pick("Pressure x rangeland", "人口圧 × 放牧地"),
        ],
        Metric::First(Milestone::Writing) => [
            lang.pick(
                "Cereal share (taxable stores)",
                "穀物の割合（課税しやすい貯蔵）",
            ),
            lang.pick("Population scale factor", "人口規模の係数"),
            lang.pick("Connectivity N_eff/N factor", "接続性 N_eff/N の係数"),
            lang.pick("Organization level", "組織の水準"),
        ],
        Metric::First(Milestone::Metallurgy) => [
            lang.pick("Ore access", "鉱石へのアクセス"),
            lang.pick("Population scale factor", "人口規模の係数"),
            lang.pick("Connectivity N_eff/N factor", "接続性 N_eff/N の係数"),
            lang.pick("Farming base x know-how", "農耕基盤 × 知識"),
        ],
        _ => [
            lang.pick(
                "Cereal share (taxable stores)",
                "穀物の割合（課税しやすい貯蔵）",
            ),
            lang.pick("Scale sqrt(pop contact pool)", "規模 √(接触圏の人口)"),
            lang.pick("Farming level", "農耕の水準"),
            lang.pick("River/irrigation factor", "河川・灌漑の係数"),
        ],
    }
}

fn dim(text: String) -> Line<'static> {
    Line::styled(text, Style::new().fg(Color::DarkGray))
}

fn value_line(label: &str, value: String) -> Line<'static> {
    Line::from(vec![
        Span::styled(format!("{label}: "), Style::new().fg(Color::Gray)),
        Span::styled(value, Style::new().add_modifier(Modifier::BOLD)),
    ])
}

fn population_text(pop: f64) -> String {
    if pop >= 1e6 {
        format!("{:.2}M", pop / 1e6)
    } else {
        format!("{:.0}k", pop / 1e3)
    }
}

/// Formats a population compactly (e.g. `3.2M`, `450k`).
pub fn compact_population(pop: f64) -> String {
    population_text(pop)
}

/// The "why here?" panel text for one report.
pub fn why_lines(lang: Lang, report: &WhyReport) -> Vec<Line<'static>> {
    let mut lines = vec![Line::styled(
        format!(
            "{} — {}",
            region_name(lang, report.region),
            metric_name(lang, report.metric)
        ),
        Style::new().fg(Color::Cyan).add_modifier(Modifier::BOLD),
    )];
    lines.push(status_line(lang, report));
    let labels = factor_labels(lang, report.metric);
    for line in &report.lines {
        lines.push(why_line(lang, line, &labels));
    }
    lines
}

fn status_line(lang: Lang, report: &WhyReport) -> Line<'static> {
    match report.status {
        WhyStatus::Reached {
            step,
            origin,
            first,
        } if matches!(report.metric, Metric::First(_)) => {
            let first_text = if first {
                lang.pick(" (world first)", "（世界初）")
            } else {
                ""
            };
            Line::styled(
                format!(
                    "{} {}: {}{first_text}",
                    lang.pick("Reached", "到達"),
                    year_text(lang, year_of_step(step)),
                    origin_text(lang, origin)
                ),
                Style::new().fg(Color::Green),
            )
        }
        WhyStatus::Reached { .. } => Line::styled(
            lang.pick("This region wins the metric", "この地域が指標の勝者"),
            Style::new().fg(Color::Green),
        ),
        WhyStatus::Pending => Line::styled(
            lang.pick("Not reached (yet) in this run", "この実行ではまだ未到達"),
            Style::new().fg(Color::Yellow),
        ),
    }
}

fn why_line(lang: Lang, line: &WhyLine, labels: &[&'static str; 4]) -> Line<'static> {
    match line {
        WhyLine::Species(v) => value_line(labels[0], format!("{v:.2}")),
        WhyLine::Population(v) => value_line(labels[1], format!("{v:.2}")),
        WhyLine::Connectivity(v) => value_line(labels[2], format!("{v:.2}")),
        WhyLine::Environment(v) => value_line(labels[3], format!("{v:.2}")),
        WhyLine::LocalHazard { total, share } => value_line(
            lang.pick(
                "Local invention (sum of hazard)",
                "地元での発明（ハザード合計）",
            ),
            format!("{total:.2} ({:.0}%)", share * 100.0),
        ),
        WhyLine::InflowHazard { total, share } => value_line(
            lang.pick("Inflow from neighbours", "近隣からの流入"),
            format!("{total:.2} ({:.0}%)", share * 100.0),
        ),
        WhyLine::TopSource { region, share } => value_line(
            lang.pick("Main source", "主な伝播元"),
            format!("{} ({:.0}%)", region_name(lang, *region), share * 100.0),
        ),
        WhyLine::Shocks(tally) => value_line(
            lang.pick("Shocks suffered", "受けたショック"),
            format!(
                "{} {} / {} {} / {} {}, {} {:.0}%",
                tally.climate,
                lang.pick("climate", "気候"),
                tally.epidemic,
                lang.pick("plague", "疫病"),
                tally.collapse,
                lang.pick("collapse", "崩壊"),
                lang.pick("pop lost", "人口損失"),
                tally.population_lost * 100.0
            ),
        ),
        WhyLine::StepsWaited(steps) => dim(format!(
            "{} {steps} {}",
            lang.pick("Waited", "待機"),
            lang.pick("centuries", "世紀")
        )),
        WhyLine::Pop(v) => value_line(lang.pick("Population", "人口"), population_text(*v)),
        WhyLine::Agri(v) => value_line(lang.pick("Farming level", "農耕の水準"), format!("{v:.2}")),
        WhyLine::Org(v) => value_line(lang.pick("Organization", "組織の水準"), format!("{v:.2}")),
        WhyLine::Tech(v) => value_line(
            lang.pick("Knowledge stock", "知識の蓄積"),
            format!("{v:.2}"),
        ),
        WhyLine::Complexity(v) => value_line(
            lang.pick("Complexity (tech x (1+org))", "複雑さ（知識×(1+組織)）"),
            format!("{v:.2}"),
        ),
        WhyLine::LeadSteps(n) => value_line(
            lang.pick("Centuries leading", "首位だった世紀数"),
            n.to_string(),
        ),
    }
}

/// Pads `text` with spaces to `width` terminal cells, counting CJK characters as two cells.
pub fn pad_to_width(text: &str, width: usize) -> String {
    let used: usize = text
        .chars()
        .map(|c| if c as u32 >= 0x2E80 { 2 } else { 1 })
        .sum();
    format!("{text}{}", " ".repeat(width.saturating_sub(used)))
}
