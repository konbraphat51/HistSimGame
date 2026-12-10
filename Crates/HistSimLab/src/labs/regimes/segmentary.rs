//! Segmentary society screen: the lineage tree with consent bars, the incident, and the four verbs with their odds.

use histsim_core::lab::regimes::segmentary::{
    BLOOD_WEALTH, PLAYER, Reply, SEASONS, SEGMENTS, SegmentarySim, coalition,
};
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Wrap};

use super::common::{DIM, Premise, center, fit, heat, pad};
use crate::i18n::Lang;
use crate::widgets::bar;

const CELL: usize = 8;

/// Header text of the scenario.
pub fn premise() -> Premise {
    Premise {
        you: (
            "elders of one minimal segment of eight; no office, no chief",
            "8分節の最小分節の長老たち。役職も首長もない",
        ),
        dilemma: (
            "answer every killing, but allies depend on kin distance",
            "殺人には応じるが、味方の数は親族の遠近で決まる",
        ),
        binding: (
            "S_c: your influence is the other segments' consent",
            "S_c: 影響力は他分節の同意そのもの",
        ),
    }
}

fn relation(level: u8, lang: Lang) -> &'static str {
    match level {
        1 => lang.pick("sister segment", "姉妹分節"),
        2 => lang.pick(
            "same maximal, other major segment",
            "同じ最大分節の別の大分節",
        ),
        3 => lang.pick("other maximal segment", "別の最大分節"),
        _ => lang.pick("an outside people", "外部の民"),
    }
}

fn bound_text(level: u8, lang: Lang) -> &'static str {
    match level {
        1 => lang.pick("your segment alone", "自分の分節だけ"),
        2 => lang.pick("your major segment (2)", "同じ大分節(2)"),
        3 => lang.pick("your maximal segment (4)", "同じ最大分節(4)"),
        _ => lang.pick("everyone (8)", "全員(8)"),
    }
}

/// Draws the body of the scenario.
pub fn draw(frame: &mut Frame, area: Rect, sim: &SegmentarySim, lang: Lang) {
    let mut lines = vec![
        status_line(sim, lang),
        incident_line(sim, lang),
        Line::raw(""),
    ];
    lines.extend(tree_lines(sim, lang));
    lines.push(Line::raw(""));
    lines.extend(verb_lines(sim, lang));
    if area.height >= 16 {
        lines.push(Line::raw(""));
        lines.extend(ladder_lines(sim, lang));
    }
    frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), area);
}

fn status_line(sim: &SegmentarySim, lang: Lang) -> Line<'static> {
    let season = sim.season().min(SEASONS);
    Line::from(vec![
        Span::styled(
            format!("{} {season}/{SEASONS}  ", lang.pick("Season", "季")),
            Style::new().add_modifier(Modifier::BOLD),
        ),
        Span::raw(format!(
            "{} {}  {} {}  ",
            lang.pick("Cattle", "牛"),
            sim.cattle(),
            lang.pick("Men lost", "戦死"),
            sim.men_lost()
        )),
        Span::styled("S_c ", Style::new().fg(Color::Magenta)),
        Span::raw(format!(
            "{} {:.2}",
            lang.pick("influence", "影響力"),
            sim.influence()
        )),
    ])
}

fn incident_line(sim: &SegmentarySim, lang: Lang) -> Line<'static> {
    let Some(incident) = sim.incident() else {
        return Line::styled(lang.pick("The scenario is over.", "シナリオ終了。"), DIM);
    };
    let relation = relation(incident.level, lang);
    let text = match (incident.opponent, lang) {
        (None, Lang::En) => "Outsiders raid all of you. ".to_string(),
        (None, Lang::Ja) => "外部の民が全員を襲った。".to_string(),
        (Some(s), Lang::En) if incident.victim_is_us => {
            format!("S{s} ({relation}) killed one of yours. ")
        }
        (Some(s), Lang::En) => format!("Your side killed a man of S{s} ({relation}). "),
        (Some(s), Lang::Ja) if incident.victim_is_us => {
            format!("S{s}({relation})があなたの者を殺した。")
        }
        (Some(s), Lang::Ja) => format!("あなたの側がS{s}({relation})の者を殺した。"),
    };
    Line::from(vec![
        Span::styled(text, Style::new().fg(Color::Red)),
        Span::raw(format!(
            "{}: {}",
            lang.pick("Bound to stand with you", "味方する義務"),
            bound_text(incident.level, lang)
        )),
    ])
}

fn tree_lines(sim: &SegmentarySim, lang: Lang) -> Vec<Line<'static>> {
    let incident = sim.incident();
    let bound = incident
        .map(|i| coalition(PLAYER, i.level))
        .unwrap_or_default();
    let mut maximal = vec![Span::raw(" ")];
    let mut major = vec![Span::raw(" ")];
    let mut names = vec![Span::raw(" ")];
    let mut bars = vec![Span::raw(" ")];
    let mut marks = vec![Span::raw(" ")];
    for s in 0..SEGMENTS {
        if s % 4 == 0 {
            maximal.push(Span::styled(
                center(
                    &format!("{} {}", lang.pick("Maximal", "最大"), s / 4 + 1),
                    CELL * 4,
                ),
                Style::new().fg(Color::Cyan),
            ));
        }
        if s % 2 == 0 {
            major.push(Span::styled(
                center(
                    &format!("{} {}", lang.pick("Major", "大"), s / 2 + 1),
                    CELL * 2,
                ),
                Style::new().fg(Color::Blue),
            ));
        }
        let own = if s == PLAYER { "*" } else { "" };
        let is_foe = incident.is_some_and(|i| i.opponent == Some(s));
        names.push(Span::styled(
            center(&format!("S{s}{own}"), CELL),
            if is_foe {
                Style::new().fg(Color::Red).add_modifier(Modifier::BOLD)
            } else if s == PLAYER {
                Style::new().fg(Color::Cyan).add_modifier(Modifier::BOLD)
            } else {
                Style::new()
            },
        ));
        let consent = sim.consent(s);
        bars.push(Span::raw(" "));
        bars.push(bar(consent, 4, heat(consent)));
        bars.push(Span::raw(" ".repeat(CELL - 5)));
        let (text, color) = mark(sim, s, is_foe, bound.contains(&s), lang);
        marks.push(Span::styled(center(text, CELL), Style::new().fg(color)));
    }
    let mut values = vec![Span::raw(" ")];
    for s in 0..SEGMENTS {
        let text = if s == PLAYER {
            "—".to_string()
        } else {
            format!("{:.2}", sim.consent(s))
        };
        values.push(Span::styled(center(&text, CELL), DIM));
    }
    vec![
        Line::from(maximal),
        Line::from(major),
        Line::from(names),
        Line::from(bars),
        Line::from(values),
        Line::from(marks),
    ]
}

fn mark(
    sim: &SegmentarySim,
    s: usize,
    is_foe: bool,
    is_bound: bool,
    lang: Lang,
) -> (&'static str, Color) {
    match sim.replies()[s] {
        Reply::Joined => return (lang.pick("✓ joins", "✓ 参戦"), Color::Green),
        Reply::Refused => return (lang.pick("✗ no", "✗ 拒否"), Color::Red),
        Reply::Silent => {}
    }
    if s == PLAYER {
        (lang.pick("you", "自分"), Color::Cyan)
    } else if is_foe {
        (lang.pick("foe", "敵"), Color::Red)
    } else if is_bound {
        (lang.pick("bound", "義務"), Color::Yellow)
    } else {
        ("", Color::Reset)
    }
}

fn verb_lines(sim: &SegmentarySim, lang: Lang) -> Vec<Line<'static>> {
    if sim.finished() {
        return Vec::new();
    }
    let outside = sim.threat_active();
    let mediate = if outside {
        lang.pick("not against outsiders", "外部の民には使えない")
            .to_string()
    } else {
        format!(
            "{:.0}% {} ({BLOOD_WEALTH} {})",
            sim.mediation_chance() * 100.0,
            lang.pick("accepted", "受諾"),
            lang.pick("cattle", "頭")
        )
    };
    vec![
        Line::from(vec![
            Span::styled("[c] ", Style::new().fg(Color::Yellow)),
            Span::raw(pad(lang.pick("call allies", "同盟を呼ぶ"), 22)),
            Span::styled("[m] ", Style::new().fg(Color::Yellow)),
            Span::raw(fit(
                &format!("{}: {mediate}", lang.pick("mediate", "調停")),
                50,
            )),
        ]),
        Line::from(vec![
            Span::styled("[r] ", Style::new().fg(Color::Yellow)),
            Span::raw(pad(
                &format!(
                    "{} ({} {})",
                    lang.pick("retaliate", "報復"),
                    sim.own_force(),
                    lang.pick("men", "人")
                ),
                22,
            )),
            Span::styled("[t] ", Style::new().fg(Color::Yellow)),
            Span::raw(lang.pick("truce (a victim loses face)", "休戦(被害側は面目を失う)")),
        ]),
    ]
}

/// The alliance ladder: who stands together at each level of opposition; the current level is highlighted.
fn ladder_lines(sim: &SegmentarySim, lang: Lang) -> Vec<Line<'static>> {
    let current = sim.incident().map(|i| i.level);
    let rows = [
        (
            1,
            lang.pick("sister segment opposes", "姉妹分節が相手"),
            "S0",
        ),
        (
            2,
            lang.pick("other major segment opposes", "別の大分節が相手"),
            "S0-S1",
        ),
        (
            3,
            lang.pick("other maximal segment opposes", "別の最大分節が相手"),
            "S0-S3",
        ),
        (
            4,
            lang.pick("an outside people attacks", "外部の民が攻撃"),
            "S0-S7",
        ),
    ];
    let mut out = vec![Line::styled(
        lang.pick(
            "Complementary opposition: kin unite at the level of the enemy, and only then.",
            "相補的対立: 親族は敵の水準で団結し、その水準でのみ団結する。",
        ),
        DIM,
    )];
    for (level, text, side) in rows {
        let here = current == Some(level);
        let style = if here {
            Style::new().fg(Color::Yellow).add_modifier(Modifier::BOLD)
        } else {
            DIM
        };
        let mark = if here { "▶" } else { " " };
        out.push(Line::styled(
            format!("{mark} {} → {side}", pad(text, 34)),
            style,
        ));
    }
    out
}
