//! Battle view: cohesion bars, casualties by phase, the cohesion-loss breakdown and the causal battle report.

use histsim_core::lab::warfare::battle::{Battle, BattleScenario, Factor, Phase, Side};
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Wrap};

use super::text::{
    battle_event, factor_name, phase_name, scenario_name, side_name, supply_name, terrain_name,
};
use super::{WarfareLab, heading, marked_bar, sparkline};
use crate::i18n::Lang;

/// Pads `text` with spaces to `width` display cells.
pub(super) fn pad(text: &str, width: usize) -> String {
    let used = Span::raw(text.to_string()).width();
    format!("{text}{}", " ".repeat(width.saturating_sub(used)))
}

fn side_color(side: Side) -> Color {
    match side {
        Side::A => Color::LightBlue,
        Side::B => Color::LightRed,
    }
}

/// Draws the battle view.
pub fn draw(lab: &WarfareLab, frame: &mut Frame, area: Rect, lang: Lang) {
    let preview;
    let battle = match &lab.battle {
        Some(battle) => battle,
        None => {
            preview = lab.scenario_battle();
            &preview
        }
    };
    let title = if lab.battle_from_campaign {
        lang.pick("Campaign battle", "作戦戦域の戦闘").to_string()
    } else {
        scenario_name(
            BattleScenario::ALL[lab.scenario % BattleScenario::ALL.len()],
            lang,
        )
        .to_string()
    };
    let bar_width =
        (area.width as usize / if area.width >= 100 { 2 } else { 1 }).saturating_sub(34);
    let compact = area.height < 30 && area.width < 100;
    let left = left_lines(battle, &title, bar_width, compact, lang);
    let right = right_lines(battle, compact, lang);
    if area.width >= 100 {
        let [l, r] = Layout::horizontal([Constraint::Percentage(50), Constraint::Percentage(50)])
            .areas(area);
        frame.render_widget(Paragraph::new(left).wrap(Wrap { trim: false }), l);
        frame.render_widget(Paragraph::new(right).wrap(Wrap { trim: false }), r);
    } else {
        let mut lines = left;
        lines.extend(right);
        frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), area);
    }
}

fn left_lines(
    battle: &Battle,
    title: &str,
    bar_width: usize,
    compact: bool,
    lang: Lang,
) -> Vec<Line<'static>> {
    let mut lines = vec![heading(title.to_string())];
    let defender = side_name(battle.defender, lang);
    lines.push(Line::from(format!(
        "{} | {}: {} | {} {}/24 | {}",
        terrain_name(battle.terrain, lang),
        lang.pick("defender", "守備側"),
        defender,
        lang.pick("hour", "時"),
        battle.hour,
        phase_name(battle.phase, lang),
    )));
    let shocks = format!(
        "{}: {} | {}: {}",
        lang.pick("surprise", "奇襲"),
        battle.surprise.map_or("-", |s| side_name(s, lang)),
        lang.pick("flank", "側面"),
        battle.flanking.map_or("-", |s| side_name(s, lang)),
    );
    lines.push(Line::from(Span::styled(
        shocks,
        Style::new().fg(Color::DarkGray),
    )));
    for side in Side::BOTH {
        lines.extend(force_lines(battle, side, bar_width, compact, lang));
    }
    lines.push(Line::from(format!(
        "{}: {:.0} / {:.0}",
        lang.pick("Total casualties (Blue / Red)", "損害合計(青/赤)"),
        battle.total_casualties(Side::A),
        battle.total_casualties(Side::B),
    )));
    lines
}

fn force_lines(
    battle: &Battle,
    side: Side,
    bar_width: usize,
    compact: bool,
    lang: Lang,
) -> Vec<Line<'static>> {
    let force = &battle.forces[side.index()];
    let color = side_color(side);
    let name = pad(side_name(side, lang), 12);
    let head = Line::from(vec![
        Span::styled(name, Style::new().fg(color).add_modifier(Modifier::BOLD)),
        Span::raw(format!(
            "{} {:>6.0}/{:.0}  {} {:.1}  {}",
            lang.pick("men", "兵"),
            force.size,
            battle.initial_size[side.index()],
            lang.pick("train", "練度"),
            force.training,
            supply_name(force.supply, lang),
        )),
    ]);
    let history: Vec<f64> = battle
        .history
        .iter()
        .map(|s| s.cohesion[side.index()])
        .collect();
    let mut bar = vec![Span::raw(format!(
        "{} {:.2} ",
        pad(lang.pick("cohesion", "凝集力"), 8),
        force.cohesion
    ))];
    bar.extend(marked_bar(
        force.cohesion,
        force.break_threshold,
        bar_width,
        color,
    ));
    bar.push(Span::styled(
        format!(" {:.2}", force.break_threshold),
        Style::new().fg(Color::Red),
    ));
    let trend = Line::from(Span::styled(
        format!(
            "{} {}",
            pad(lang.pick("history", "推移"), 8),
            sparkline(&history, 40)
        ),
        Style::new().fg(Color::DarkGray),
    ));
    if compact {
        vec![head, Line::from(bar)]
    } else {
        vec![head, Line::from(bar), trend]
    }
}

fn right_lines(battle: &Battle, compact: bool, lang: Lang) -> Vec<Line<'static>> {
    let mut lines = vec![heading(
        lang.pick(
            "Why cohesion falls (points lost, cumulative)",
            "凝集力が下がる理由(累計の低下ポイント)",
        )
        .to_string(),
    )];
    lines.push(Line::from(Span::styled(
        format!(
            "{} {:>8} {:>8}",
            pad("", 26),
            lang.pick("Blue", "青"),
            lang.pick("Red", "赤")
        ),
        Style::new().fg(Color::DarkGray),
    )));
    for factor in Factor::ALL {
        let cells = [Side::A, Side::B].map(|s| factor_loss(battle, s, factor));
        if cells[0] + cells[1] < 0.0005 {
            continue;
        }
        lines.push(Line::from(format!(
            "{} {:>8.0} {:>8.0}",
            pad(factor_name(factor, lang), 26),
            cells[0] * 100.0,
            cells[1] * 100.0
        )));
    }
    if !compact {
        lines.push(Line::from(""));
    }
    lines.extend(report_lines(battle, compact, lang));
    lines
}

fn factor_loss(battle: &Battle, side: Side, factor: Factor) -> f64 {
    let index = Factor::ALL.iter().position(|f| *f == factor).unwrap_or(0);
    battle.cohesion_loss[side.index()][index]
}

fn report_lines(battle: &Battle, compact: bool, lang: Lang) -> Vec<Line<'static>> {
    let mut lines = Vec::new();
    if !compact {
        lines.push(heading(lang.pick("Battle report", "戦闘報告").to_string()));
    }
    for event in &battle.events {
        lines.push(Line::from(format!(
            "{} {}: {}",
            lang.pick("hour", "時"),
            event.hour,
            battle_event(event.kind, lang)
        )));
    }
    if battle.phase == Phase::Engagement && battle.events.is_empty() {
        lines.push(Line::from(
            lang.pick(
                "Space: next hour | b: fight to the end",
                "Space:1時間進める | b:決着まで",
            )
            .to_string(),
        ));
    }
    let Some(loser) = battle.loser() else {
        if battle.phase == Phase::Finished {
            lines.push(Line::from(
                lang.pick("No winner: nobody broke.", "勝者なし:誰も崩れなかった。")
                    .to_string(),
            ));
        }
        return lines;
    };
    let shares = battle
        .report_contributions()
        .iter()
        .map(|(f, s)| format!("{} {:.0}%", factor_name(*f, lang), s * 100.0))
        .collect::<Vec<_>>()
        .join(", ");
    lines.push(Line::from(vec![
        Span::styled(
            format!(
                "{} {} ",
                side_name(loser, lang),
                lang.pick("lost: cohesion broke at hour", "敗北:凝集力が崩れた時刻")
            ),
            Style::new()
                .fg(side_color(loser))
                .add_modifier(Modifier::BOLD),
        ),
        Span::raw(battle.broke_hour.unwrap_or(0).to_string()),
    ]));
    lines.push(Line::from(format!(
        "{}: {}",
        lang.pick("Contribution to the break", "崩壊への寄与"),
        shares
    )));
    lines.push(Line::from(format!(
        "{} {:.0} ({}: {:.0}%), {} {:.0}",
        lang.pick("Loser casualties", "敗者の損害"),
        battle.total_casualties(loser),
        lang.pick("in pursuit", "追撃で"),
        battle.pursuit_share(loser) * 100.0,
        lang.pick("winner", "勝者"),
        battle.total_casualties(loser.other()),
    )));
    lines
}
