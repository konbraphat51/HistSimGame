//! Communal federation screen: communes with members, incomes inside and alone, mandates and the vote on the sharing rate.

use histsim_core::lab::regimes::communal::{
    ARMS_COST, ARMS_NEEDED, COMMUNES, CommunalSim, MACHINERY_COST, SEASONS, letter,
};
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Wrap};

use super::common::{DIM, Premise, pad};
use crate::i18n::Lang;

/// Header text of the scenario.
pub fn premise() -> Premise {
    Premise {
        you: (
            "congress of recallable delegates of six communes",
            "6コミューンのリコール可能な代議員会議",
        ),
        dilemma: (
            "high sharing is equality; talent exits, the richest may withdraw",
            "高分配は平等だが才能が去り、豊かな村は脱退しうる",
        ),
        binding: (
            "S_c, S_l: solidarity and talent; arms need market income",
            "S_c/S_l: 連帯と才能。武器には市場収入が必要",
        ),
    }
}

/// Draws the body of the scenario.
pub fn draw(frame: &mut Frame, area: Rect, sim: &CommunalSim, lang: Lang) {
    let votes = sim.votes_on(sim.proposal());
    let yes = votes.iter().flatten().filter(|v| v.yes).count();
    let mut lines = vec![Line::styled(
        format!(
            "  {} {} {} {} {} {}",
            pad(lang.pick("Commune", "コミューン"), 13),
            pad(lang.pick("Members L/M/H", "成員 低/中/高"), 15),
            pad(lang.pick("Alone", "単独"), 6),
            pad(lang.pick("Inside", "連邦内"), 7),
            pad(lang.pick("Mandate", "委任範囲"), 9),
            lang.pick("Vote", "票"),
        ),
        DIM,
    )];
    for i in 0..COMMUNES {
        lines.push(commune_line(sim, i, &votes, lang));
    }
    lines.push(Line::from(vec![
        Span::raw(format!(
            "{} {:.0}%  {} ",
            lang.pick("Sharing", "分配率"),
            sim.sharing() * 100.0,
            lang.pick("proposal", "提案"),
        )),
        Span::styled(
            format!("{:.0}%", sim.proposal() * 100.0),
            Style::new().fg(Color::Yellow).add_modifier(Modifier::BOLD),
        ),
        Span::raw(format!(
            " ({yes}/{} {})  {} {}/{SEASONS}",
            sim.votes_needed(),
            lang.pick("mandates allow", "票が許容"),
            lang.pick("season", "季"),
            sim.season().min(SEASONS),
        )),
    ]));
    lines.push(Line::from(vec![
        Span::styled("S_f ", Style::new().fg(Color::Magenta)),
        Span::raw(format!(
            "{} {:.0}%  {} {:.1}  {} {}  {} {}/{ARMS_NEEDED}",
            lang.pick("market sales", "市場販売"),
            sim.market() * 100.0,
            lang.pick("fund", "基金"),
            sim.fund(),
            lang.pick("machines", "機械"),
            sim.machinery(),
            lang.pick("arms", "武器"),
            sim.arms(),
        )),
    ]));
    lines.push(talent_line(sim, lang));
    if area.height >= 15 {
        lines.push(Line::raw(""));
        lines.extend(class_lines(sim, lang));
        lines.push(Line::styled(
            format!(
                "{} {MACHINERY_COST:.0}, {} {ARMS_COST:.0} ({})",
                lang.pick("Costs: machinery", "費用: 機械"),
                lang.pick("arms", "武器"),
                lang.pick(
                    "an army column arrives in season 9",
                    "第9季に軍の縦隊が到着"
                ),
            ),
            DIM,
        ));
    }
    frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), area);
}

fn commune_line(
    sim: &CommunalSim,
    i: usize,
    votes: &[Option<histsim_core::lab::regimes::communal::Vote>],
    lang: Lang,
) -> Line<'static> {
    let c = sim.communes()[i];
    let name = format!("{} {}", lang.pick("Commune", "コミューン"), letter(i));
    if !c.in_federation {
        return Line::styled(
            format!(
                "  {}{}",
                pad(&name, 13),
                lang.pick("withdrew (see log for why)", "脱退(理由はログ参照)")
            ),
            DIM,
        );
    }
    let members = format!(
        "{:.0}/{:.0}/{:.0}",
        c.members[0], c.members[1], c.members[2]
    );
    let (mandate, vote) = match votes[i] {
        Some(v) => (
            format!(
                "{:.0}-{:.0}%",
                (v.preferred - 0.2).max(0.0) * 100.0,
                (v.preferred + 0.2).min(1.0) * 100.0
            ),
            if v.yes {
                ("✓", Color::Green)
            } else {
                ("✗", Color::Red)
            },
        ),
        None => ("—".to_string(), ("", Color::Reset)),
    };
    Line::from(vec![
        Span::raw(format!("  {}", pad(&name, 13))),
        Span::raw(format!("{} ", pad(&members, 15))),
        Span::raw(format!("{} ", pad(&format!("{:.2}", sim.own_mean(i)), 6))),
        Span::raw(format!(
            "{} ",
            pad(
                &format!(
                    "{:.2}",
                    sim.pool_mean() * sim.sharing() + (1.0 - sim.sharing()) * sim.own_mean(i)
                ),
                7
            )
        )),
        Span::raw(format!("{} ", pad(&mandate, 9))),
        Span::styled(vote.0, Style::new().fg(vote.1)),
    ])
}

fn talent_line(sim: &CommunalSim, lang: Lang) -> Line<'static> {
    let exits = sim.exits_by_class();
    // The first commune still in the federation illustrates the high-skill member's choice.
    let inside = (0..COMMUNES)
        .find(|&i| sim.communes()[i].in_federation)
        .map_or(0.0, |i| sim.inside_income(i, 2));
    let outside = sim.outside_income(2);
    let leaving = outside > inside;
    Line::from(vec![
        Span::raw(format!(
            "{} {} {inside:.2} {} {outside:.2} ",
            lang.pick("High-skill member:", "高技能の成員:"),
            lang.pick("inside", "連邦内"),
            lang.pick("vs outside", "対外部"),
        )),
        Span::styled(
            if leaving {
                lang.pick("→ leaving", "→ 離脱へ")
            } else {
                lang.pick("→ staying", "→ 残留")
            },
            Style::new().fg(if leaving { Color::Red } else { Color::Green }),
        ),
        Span::raw(format!(
            "  {} {:.0}/{:.0}/{:.0}",
            lang.pick("left L/M/H", "離脱 低/中/高"),
            exits[0],
            exits[1],
            exits[2]
        )),
    ])
}

/// Mean income inside the federation against the outside wage, per skill class: the exit incentive.
fn class_lines(sim: &CommunalSim, lang: Lang) -> Vec<Line<'static>> {
    let alive: Vec<usize> = (0..COMMUNES)
        .filter(|&i| sim.communes()[i].in_federation)
        .collect();
    let names = [
        lang.pick("low-skill", "低技能"),
        lang.pick("middle-skill", "中技能"),
        lang.pick("high-skill", "高技能"),
    ];
    let mut out = vec![Line::styled(
        lang.pick(
            "Exit incentive by skill (mean inside income vs outside wage after the cost of leaving):",
            "技能別の離脱誘因(連邦内の平均収入と、離脱費用を引いた外部賃金):",
        ),
        DIM,
    )];
    for (class, name) in names.iter().enumerate() {
        let inside = alive
            .iter()
            .map(|&i| sim.inside_income(i, class))
            .sum::<f64>()
            / alive.len().max(1) as f64;
        let outside = sim.outside_income(class);
        let leaving = outside > inside;
        out.push(Line::from(vec![
            Span::raw(format!("  {} {inside:.2} vs {outside:.2} ", pad(name, 14))),
            Span::styled(
                if leaving {
                    lang.pick("leaves", "離脱")
                } else {
                    lang.pick("stays", "残留")
                },
                Style::new().fg(if leaving { Color::Red } else { Color::Green }),
            ),
        ]));
    }
    out
}
