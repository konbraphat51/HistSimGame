//! Bargaining view: beliefs, the bargaining range, the offer slider and the reason talks fail.

use histsim_core::lab::warfare::bargaining::{
    Bargaining, Diagnosis, HORIZON, Mechanism, PLAYER, RIVAL, Status,
};
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Wrap};

use super::battle_view::pad;
use super::text::{bargain_aims, bargain_event, bargain_scenario_name, mechanism_name};
use super::{WarfareLab, heading};
use crate::i18n::Lang;

/// Draws the bargaining view.
pub fn draw(lab: &WarfareLab, frame: &mut Frame, area: Rect, lang: Lang) {
    let game = &lab.bargaining;
    let diagnosis = game.diagnose();
    let compact = area.height < 30;
    let mut lines = header_lines(game, lang);
    lines.extend(belief_lines(game, &diagnosis, lang));
    lines.extend(range_lines(game, &diagnosis, area.width as usize, lang));
    lines.push(offer_line(game, lang));
    lines.extend(reason_lines(game, &diagnosis, compact, lang));
    lines.extend(log_lines(game, compact, lang));
    frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: true }), area);
}

fn percent(value: f64) -> String {
    format!("{:.0}%", value * 100.0)
}

fn header_lines(game: &Bargaining, lang: Lang) -> Vec<Line<'static>> {
    let (status, color) = match game.status {
        Status::Negotiating => (lang.pick("NEGOTIATING", "交渉中").to_string(), Color::Green),
        Status::War => (lang.pick("WAR", "戦争中").to_string(), Color::Red),
        Status::Settled(x) => (
            format!(
                "{} {}",
                lang.pick("SETTLED, your share", "合意、自国の取り分"),
                percent(x)
            ),
            Color::Cyan,
        ),
    };
    vec![
        Line::from(vec![
            Span::styled(
                format!("{} ", bargain_scenario_name(game.kind, lang)),
                Style::new().add_modifier(Modifier::BOLD).fg(Color::Cyan),
            ),
            Span::styled(
                format!("| {} {} | {}", lang.pick("year", "年"), game.year, status),
                Style::new().fg(color).add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(Span::styled(
            bargain_aims(game.kind, lang),
            Style::new().fg(Color::DarkGray),
        )),
    ]
}

fn belief_lines(game: &Bargaining, d: &Diagnosis, lang: Lang) -> Vec<Line<'static>> {
    let interval = |i: usize| {
        format!(
            "{}-{}",
            percent(d.intervals[i].0),
            percent(d.intervals[i].1)
        )
    };
    vec![
        Line::from(format!(
            "{} {} [{}] | {} {} [{}] | {} {}",
            lang.pick("You think you win:", "自国の勝率の自己推定:"),
            percent(d.estimates[PLAYER]),
            interval(PLAYER),
            lang.pick("Rival thinks you win:", "相手が見る自国の勝率:"),
            percent(d.estimates[RIVAL]),
            interval(RIVAL),
            lang.pick("truth (hidden):", "真の値(非公開):"),
            percent(d.true_chance),
        )),
        Line::from(format!(
            "{} {:.0} (±{:.0}%) | {} {:.0} (±{:.0}%) | {} {:.0} / {:.0}",
            lang.pick("Your belief of rival strength:", "相手戦力への自国の見積:"),
            game.beliefs[PLAYER].mean_log.exp(),
            game.beliefs[PLAYER].sigma * 100.0,
            lang.pick("rival's belief of yours:", "相手の見積:"),
            game.beliefs[RIVAL].mean_log.exp(),
            game.beliefs[RIVAL].sigma * 100.0,
            lang.pick("true strengths:", "真の戦力:"),
            game.polities[PLAYER].capability,
            game.polities[RIVAL].capability,
        )),
    ]
}

/// Builds a bar of `width` cells with `fill` over [lo, hi] in [0, 1].
fn segment(width: usize, lo: f64, hi: f64, fill: char, rest: char) -> String {
    let cell = |x: f64| (x.clamp(0.0, 1.0) * (width.saturating_sub(1)) as f64).round() as usize;
    let (a, b) = (cell(lo.min(hi)), cell(lo.max(hi)));
    (0..width)
        .map(|i| if i >= a && i <= b { fill } else { rest })
        .collect()
}

fn range_lines(game: &Bargaining, d: &Diagnosis, width: usize, lang: Lang) -> Vec<Line<'static>> {
    let label_width = 20;
    let bar_width = width.saturating_sub(label_width + 2).clamp(10, 100);
    let (lo, hi) = d.thresholds;
    let mut lines = vec![heading(
        lang.pick(
            "Bargaining range (share of the stake going to you)",
            "交渉可能範囲(自国の取り分)",
        )
        .to_string(),
    )];
    let believed_ok = lo <= hi;
    let (fill, color) = if believed_ok {
        ('█', Color::Green)
    } else {
        ('░', Color::Red)
    };
    lines.push(Line::from(vec![
        Span::raw(pad(
            lang.pick("as you both see", "双方の見立て"),
            label_width,
        )),
        Span::styled(
            segment(bar_width, lo, hi, fill, '·'),
            Style::new().fg(color),
        ),
    ]));
    let settlement = d
        .settlement
        .map(|(a, b)| segment(bar_width, a, b, '═', '·'))
        .unwrap_or_else(|| "·".repeat(bar_width));
    lines.push(Line::from(vec![
        Span::raw(pad(
            lang.pick("settlement possible", "合意可能域"),
            label_width,
        )),
        Span::styled(settlement, Style::new().fg(Color::Cyan)),
    ]));
    lines.push(Line::from(vec![
        Span::raw(pad(
            lang.pick("truth (hidden)", "真の範囲(非公開)"),
            label_width,
        )),
        Span::styled(
            segment(bar_width, d.true_range.0, d.true_range.1, '─', ' '),
            Style::new().fg(Color::DarkGray),
        ),
    ]));
    let offer = game.tabled_offer();
    let marker = segment(bar_width, offer, offer, '▲', ' ');
    lines.push(Line::from(vec![
        Span::raw(pad(lang.pick("your offer", "自国の提案"), label_width)),
        Span::styled(marker, Style::new().fg(Color::Yellow)),
    ]));
    let note = if believed_ok {
        lang.pick(
            "you accept from the left edge, the rival up to the right edge of the green bar",
            "自国は緑の左端以上、相手は右端以下なら受諾",
        )
    } else {
        lang.pick(
            "red gap: each side's war estimate exceeds what the other will pay",
            "赤い隙間:双方の戦争見込みが相手の支払える額を上回る",
        )
    };
    lines.push(Line::from(Span::styled(
        note,
        Style::new().fg(Color::DarkGray),
    )));
    lines
}

fn reason_lines(game: &Bargaining, d: &Diagnosis, compact: bool, lang: Lang) -> Vec<Line<'static>> {
    let mut lines = vec![heading(
        lang.pick(
            "Why talks fail (or why they can succeed)",
            "交渉が決裂する(あるいは成立する)理由",
        )
        .to_string(),
    )];
    match d.settlement {
        Some((a, b)) => lines.push(Line::from(Span::styled(
            format!(
                "{} {}-{}",
                lang.pick(
                    "A settlement exists: both sides prefer it to war, share for you",
                    "合意は可能:双方が戦争より好む、自国の取り分"
                ),
                percent(a),
                percent(b)
            ),
            Style::new().fg(Color::Green),
        ))),
        None => {
            for mechanism in &d.mechanisms {
                lines.push(Line::from(Span::styled(
                    format!(
                        "! {}: {}",
                        mechanism_name(*mechanism, lang),
                        mechanism_detail(game, d, *mechanism, compact, lang)
                    ),
                    Style::new().fg(Color::Red),
                )));
            }
        }
    }
    lines.push(Line::from(Span::styled(
        format!(
            "{} {:+.2} vs {} {:.2} | {} {:.2} ({}) | {}",
            lang.pick("optimism gap", "楽観の差"),
            d.optimism_gap,
            lang.pick("war costs", "戦争費用"),
            d.cost_total,
            lang.pick("power shift", "力の移動"),
            d.power_shift,
            match d.declining {
                Some(PLAYER) => lang.pick("you decline", "自国が衰退"),
                Some(_) => lang.pick("rival declines", "相手が衰退"),
                None => lang.pick("stable", "安定"),
            },
            if game.indivisible {
                lang.pick("stake indivisible", "争点は分割不能")
            } else {
                lang.pick("stake divisible", "争点は分割可能")
            },
        ),
        Style::new().fg(Color::DarkGray),
    )));
    lines
}

fn mechanism_detail(
    game: &Bargaining,
    d: &Diagnosis,
    mechanism: Mechanism,
    compact: bool,
    lang: Lang,
) -> String {
    let explain = |long_en, long_ja, short_en, short_ja| {
        if compact {
            lang.pick(short_en, short_ja)
        } else {
            lang.pick(long_en, long_ja)
        }
    };
    match mechanism {
        Mechanism::PrivateInformation => format!(
            "{} {:.2} > {} {:.2}. {}",
            lang.pick("optimism gap", "楽観の差"),
            d.optimism_gap,
            lang.pick("costs", "費用"),
            d.cost_total,
            explain(
                "Both expect to do better at war than the other will pay; battles or costly signals reveal the truth.",
                "双方が相手の支払額より戦争で得ると見込む。戦闘や費用のかかる信号が真実を明かす。",
                "each expects more from war.",
                "双方が戦争に期待。"
            )
        ),
        Mechanism::CommitmentProblem => format!(
            "{} {:.2} > {} {:.2} ({} {}). {}",
            lang.pick("power shift", "力の移動"),
            d.power_shift,
            lang.pick("costs", "費用"),
            d.cost_total,
            HORIZON,
            lang.pick("yrs", "年"),
            explain(
                "The rising side cannot promise not to exploit its future strength: preventive war.",
                "台頭側は将来の力を使わないと約束できない:予防戦争の誘因。",
                "rising side cannot promise restraint.",
                "台頭側は自制を約束できない。"
            )
        ),
        Mechanism::Indivisibility => format!(
            "{} ({}).",
            explain(
                "The stake cannot be split: only 0% or 100% is possible, and neither is acceptable to both",
                "争点は分割できず0%か100%のみ。双方が受け入れる点がない",
                "only 0% or 100% possible",
                "0%か100%のみ"
            ),
            if game.tabled_offer() > 0.5 {
                "100%"
            } else {
                "0%"
            }
        ),
    }
}

fn offer_line(game: &Bargaining, lang: Lang) -> Line<'static> {
    Line::from(vec![
        Span::styled(
            format!(
                "{} {} ",
                lang.pick("Offer (share for you):", "提案(自国の取り分):"),
                percent(game.tabled_offer())
            ),
            Style::new().fg(Color::Yellow).add_modifier(Modifier::BOLD),
        ),
        Span::raw(format!(
            "| {} {:.2} | {} {:.2} | {} {}",
            lang.pick("readiness", "動員度"),
            game.readiness,
            lang.pick("treasury burnt", "消費した国庫"),
            game.sunk_cost,
            lang.pick("battles", "戦闘"),
            game.battles
        )),
    ])
}

fn log_lines(game: &Bargaining, compact: bool, lang: Lang) -> Vec<Line<'static>> {
    let mut lines = vec![heading(lang.pick("Log", "記録").to_string())];
    let skip = game.log.len().saturating_sub(if compact { 3 } else { 6 });
    for entry in game.log.iter().skip(skip) {
        lines.push(Line::from(format!(
            "{} {}: {}",
            lang.pick("year", "年"),
            entry.year,
            bargain_event(entry.event, lang)
        )));
    }
    lines
}
