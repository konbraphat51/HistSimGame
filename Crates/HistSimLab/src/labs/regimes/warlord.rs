//! Warlord domain screen: districts with the present value of plunder against protection, officers, rival threat and horizon.

use histsim_core::lab::regimes::warlord::{
    DISTRICTS, Fall, OFFICER_PAY, OFFICERS, Policy, SEASONS, WarlordSim, horizon_threshold,
};
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Wrap};

use super::common::{DIM, Premise, heat, pad};
use crate::i18n::Lang;
use crate::widgets::bar;

/// Header text of the scenario.
pub fn premise() -> Premise {
    Premise {
        you: (
            "leader of an armed band: five districts, three officers to pay",
            "5地区を押さえる武装集団の首領(部下3人)",
        ),
        dilemma: (
            "plunder pays today; protection pays only if you last",
            "略奪は今日、保護は明日以降に報われる",
        ),
        binding: (
            "S_f, S_c of officers: unpaid officers defect with a district",
            "部下のS_f/S_c: 無給の部下は地区ごと寝返る",
        ),
    }
}

/// Draws the body of the scenario.
pub fn draw(frame: &mut Frame, area: Rect, sim: &WarlordSim, selected: usize, lang: Lang) {
    let mut lines = vec![Line::from(vec![Span::styled(
        pad(
            &format!(
                "  {}  {}  {}   {}   {}",
                lang.pick("District", "地区"),
                lang.pick("Policy", "方針"),
                lang.pick("Output", "産出"),
                lang.pick("PV plunder", "略奪の現在価値"),
                lang.pick("PV protect", "保護の現在価値"),
            ),
            70,
        ),
        DIM,
    )])];
    for i in 0..DISTRICTS {
        lines.push(district_line(sim, i, i == selected, lang));
    }
    lines.push(Line::raw(""));
    lines.extend(state_lines(sim, selected, lang));
    if area.height >= 17 {
        lines.extend(formula_lines(sim, lang));
    }
    if sim.finished() {
        lines.push(Line::styled(
            end_text(sim, lang),
            Style::new().fg(Color::Red),
        ));
    }
    frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), area);
}

fn end_text(sim: &WarlordSim, lang: Lang) -> &'static str {
    match sim.fall() {
        Some(Fall::Overthrown) => lang.pick("You were overthrown.", "あなたは打倒された。"),
        None => lang.pick("The scenario is over.", "シナリオ終了。"),
    }
}

fn district_line(sim: &WarlordSim, i: usize, selected: bool, lang: Lang) -> Line<'static> {
    let d = sim.districts()[i];
    let cursor = if selected { "▶" } else { " " };
    if !d.held {
        return Line::styled(
            format!(
                "{cursor} {}  {}",
                i + 1,
                lang.pick("lost to a defector", "寝返った部下に奪われた")
            ),
            DIM,
        );
    }
    let plunder = sim.plunder_value(i);
    let protect = sim.protect_value(i);
    let (policy, color) = match d.policy {
        Policy::Protect => (lang.pick("PROTECT", "保護"), Color::Green),
        Policy::Plunder => (lang.pick("PLUNDER", "略奪"), Color::Red),
    };
    let better = if protect > plunder {
        lang.pick("protect ✓", "保護が有利")
    } else {
        lang.pick("plunder ✓", "略奪が有利")
    };
    Line::from(vec![
        Span::styled(
            format!("{cursor} {}  ", i + 1),
            Style::new().add_modifier(Modifier::BOLD),
        ),
        Span::styled(pad(policy, 9), Style::new().fg(color)),
        Span::raw(format!("{:>5.1}   ", d.output)),
        Span::raw(format!("{plunder:>8.1}  {protect:>8.1}   ")),
        Span::styled(better, Style::new().fg(Color::Yellow)),
    ])
}

fn state_lines(sim: &WarlordSim, selected: usize, lang: Lang) -> Vec<Line<'static>> {
    let district = sim.districts()[selected];
    let threshold = horizon_threshold(district.output.max(1.0), district.capacity, sim.rate());
    let threshold_text = threshold.map_or("—".to_string(), |t| t.to_string());
    let mut officers = vec![Span::styled(
        format!("{} ", lang.pick("Officers (S_c)", "部下の忠誠(S_c)")),
        Style::new().fg(Color::Magenta),
    )];
    for i in 0..OFFICERS {
        match sim.loyalty().get(i) {
            Some(l) => {
                officers.push(bar(*l, 5, heat(*l)));
                officers.push(Span::raw(format!(" {l:.2}  ")));
            }
            None => officers.push(Span::styled(lang.pick("(defected)  ", "(寝返り)  "), DIM)),
        }
    }
    vec![
        Line::from(vec![
            Span::styled("S_f ", Style::new().fg(Color::Magenta)),
            Span::raw(format!(
                "{} {:.1}   {} {:.1} ({OFFICER_PAY} × {})   {} {:.0}%   {} {}/{SEASONS}",
                lang.pick("treasury", "国庫"),
                sim.treasury(),
                lang.pick("payroll", "給与"),
                sim.payroll(),
                sim.loyalty().len(),
                lang.pick("tax", "税率"),
                sim.rate() * 100.0,
                lang.pick("season", "季"),
                sim.season().min(SEASONS),
            )),
        ]),
        Line::from(officers),
        Line::from(vec![
            Span::raw(format!("{} ", lang.pick("Rival threat", "敵の脅威"))),
            bar(sim.threat(), 8, Color::Red),
            Span::raw(format!(
                "  {} {:.0}%/{}  {} {:.1} {}",
                lang.pick("hazard", "失脚の危険"),
                sim.hazard() * 100.0,
                lang.pick("season", "季"),
                lang.pick("horizon", "見込み期間"),
                sim.horizon(),
                lang.pick("seasons", "季"),
            )),
        ]),
        Line::styled(
            format!(
                "{} {threshold_text} {}",
                lang.pick(
                    "Protecting the selected district beats plundering it only if you expect to rule at least",
                    "保護が略奪に勝つのは、支配が続く見込みが少なくとも"
                ),
                lang.pick("seasons.", "季ある場合だけ。"),
            ),
            DIM,
        ),
    ]
}

/// Explains where the present values come from, for the roomy layout.
fn formula_lines(sim: &WarlordSim, lang: Lang) -> Vec<Line<'static>> {
    vec![
        Line::raw(""),
        Line::styled(
            lang.pick(
                "PV plunder = 2.0 × output now (movable wealth), after which output falls to a quarter.",
                "略奪の現在価値 = 今の産出×2.0(持ち出せる富)。その後、産出は4分の1に落ちる。",
            ),
            DIM,
        ),
        Line::styled(
            format!(
                "{} {:.0}% × output each season, discounted by 0.9 and by the chance {:.0}% that you fall; protected output regrows toward capacity.",
                lang.pick("PV protect = tax", "保護の現在価値 = 毎季 税率"),
                sim.rate() * 100.0,
                sim.hazard() * 100.0,
            ),
            DIM,
        ),
        Line::styled(
            lang.pick(
                "A rival's column raises the threat, the horizon shortens, and plunder becomes the rational choice.",
                "敵の攻勢で脅威が上がると見込み期間が縮み、略奪が合理的な選択になる。",
            ),
            DIM,
        ),
    ]
}
