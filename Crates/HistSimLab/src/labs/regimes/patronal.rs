//! Patronal regime screen: the client pyramid with access, loyalty and the rents expected from patron versus rival.

use histsim_core::lab::regimes::patronal::{
    ACCESS_BUDGET, ACCESS_MAX, CLIENT_SPECS, CLIENTS, ELECTION_EVERY, Ending, PatronalSim, SEASONS,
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
            "patron atop eight clients (governors, oligarch, security, media)",
            "8人の庇護民(知事・財閥・治安・メディア)の頂点のパトロン",
        ),
        dilemma: (
            "the able grow the economy but cost more; the loyal keep you safe",
            "有能な者は経済を伸ばすが高くつき、忠実な者は身を守る",
        ),
        binding: (
            "S_c: loyalty = rents expected from you vs a rival; age moves all",
            "S_c: 忠誠=あなたと敵の見込み取り分の比較。年齢が全員を動かす",
        ),
    }
}

/// Draws the body of the scenario.
pub fn draw(frame: &mut Frame, area: Rect, sim: &PatronalSim, selected: usize, lang: Lang) {
    let mut lines = vec![Line::styled(
        format!(
            "  {} {} {} {} {}",
            pad(lang.pick("Client", "庇護民"), 20),
            pad(lang.pick("Skill", "能力"), 5),
            pad(lang.pick("Access", "アクセス"), 9),
            pad(lang.pick("Loyalty", "忠誠"), 13),
            lang.pick("rents you / rival", "あなた/敵の取り分"),
        ),
        DIM,
    )];
    for i in 0..CLIENTS {
        lines.push(client_line(sim, i, i == selected, lang));
    }
    lines.extend(state_lines(sim, lang, area.height >= 17));
    frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), area);
}

fn client_line(sim: &PatronalSim, i: usize, selected: bool, lang: Lang) -> Line<'static> {
    let spec = CLIENT_SPECS[i];
    let client = sim.clients()[i];
    let b = sim.breakdown(i);
    let cursor = if selected { "▶ " } else { "  " };
    let dots: String = (0..ACCESS_MAX)
        .map(|k| if k < client.access { '●' } else { '○' })
        .collect();
    let status = if client.defected {
        Span::styled(
            lang.pick(" DEFECTED", " 離反"),
            Style::new().fg(Color::Red).add_modifier(Modifier::BOLD),
        )
    } else {
        Span::raw("")
    };
    let name = lang.pick(spec.en, spec.ja);
    Line::from(vec![
        Span::styled(
            format!("{cursor}{}", pad(name, 20)),
            if selected {
                Style::new().add_modifier(Modifier::BOLD)
            } else {
                Style::new()
            },
        ),
        Span::raw(format!("{} ", pad(&format!("{:.2}", spec.competence), 5))),
        Span::raw(format!("{dots} ")),
        Span::raw("   "),
        bar(client.loyalty, 6, heat((client.loyalty - 0.3) / 0.4)),
        Span::raw(format!(" {:.2}  ", client.loyalty)),
        Span::raw(format!("{:.2} / {:.2}", b.from_patron, b.from_rival)),
        status,
    ])
}

fn state_lines(sim: &PatronalSim, lang: Lang, tall: bool) -> Vec<Line<'static>> {
    let years_left = sim.term_end().saturating_sub(sim.season());
    let next_election = (ELECTION_EVERY - sim.season() % ELECTION_EVERY) % ELECTION_EVERY;
    let election = if next_election == 0 {
        lang.pick("election this season", "今季選挙").to_string()
    } else {
        format!("{} {next_election}", lang.pick("election in", "選挙まで"))
    };
    let mut out = vec![
        Line::from(vec![
            Span::raw(format!(
                "{} {}/{SEASONS}  {} {}  {} {}  ",
                lang.pick("Season", "季"),
                sim.season().min(SEASONS),
                lang.pick("age", "年齢"),
                sim.age(),
                lang.pick("term ends in", "任期終了まで"),
                years_left,
            )),
            Span::styled("S_c ", Style::new().fg(Color::Magenta)),
            Span::raw(format!(
                "{} {:.2}  {} {:.2}",
                lang.pick("security", "安全"),
                sim.security(),
                lang.pick("belief you stay", "留任の見込み"),
                sim.survival_belief()
            )),
        ]),
        Line::raw(format!(
            "{} {:.0}%  {} {:+.1}%  {} {:.0}  {} {}/{ACCESS_BUDGET}  {}, {} {:.0}%",
            lang.pick("Poll", "支持率"),
            sim.poll() * 100.0,
            lang.pick("growth", "成長"),
            sim.growth() * 100.0,
            lang.pick("economy", "経済"),
            sim.economy(),
            lang.pick("free", "未配分"),
            sim.free_points(),
            election,
            lang.pick("vote", "得票"),
            sim.expected_vote() * 100.0,
        )),
    ];
    if tall {
        let c = sim.belief_causes();
        out.push(Line::styled(
            format!(
                "{} 1 - {:.2} ({}) - {:.2} ({}) - {:.2} ({}), × {:.2} ({} {})",
                lang.pick("Belief you stay =", "留任の見込み ="),
                c.age,
                lang.pick("age", "年齢"),
                c.lame_duck,
                lang.pick("lame duck", "レームダック"),
                c.poll,
                lang.pick("poll", "支持率"),
                c.contagion,
                sim.defected_count(),
                lang.pick("defected", "離反済み"),
            ),
            DIM,
        ));
        out.push(Line::styled(
            lang.pick(
                "Loyalty = rents from you / (rents from you + rival's offer); rents from you = access × 0.8 × belief. Below 0.5 a client defects.",
                "忠誠 = あなたからの取り分 /(あなた+敵の提示)。あなたからの取り分 = アクセス×0.8×留任の見込み。0.5未満で離反。",
            ),
            DIM,
        ));
    }
    if years_left <= 3 && sim.ending().is_none() {
        out.push(Line::styled(
            lang.pick(
                "The term end is near: clients start to look past you. [t] referendum to extend (poll -8).",
                "任期終了が近く、庇護民はあなたの先を見始めた。[t]で延長の国民投票(支持率-8)。",
            ),
            Style::new().fg(Color::Yellow),
        ));
    }
    if let Some(ending) = sim.ending() {
        let text = match ending {
            Ending::Survived => lang.pick("You stayed in power.", "あなたは権力を保った。"),
            Ending::LostElection => lang.pick("You lost the election.", "選挙に敗れた。"),
            Ending::Abandoned => lang.pick("Your clients abandoned you.", "庇護民に見捨てられた。"),
        };
        out.push(Line::styled(text, Style::new().fg(Color::Red)));
    }
    out
}
