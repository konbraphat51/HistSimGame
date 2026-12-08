//! Rendering of the technology lab: header, knowledge list with fog, why/info panel and event log.

use histsim_core::lab::knowledge::{
    Component, KNOWN, KnowledgeWorld, NODE_COUNT, NODES, NodeState, Origin,
};
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Paragraph, Wrap};

use super::text::{
    component_name, describe_event, field_name, hazard_formula, polity_label, raw_node_name,
    resource_name, style_name,
};
use super::{KnowledgeLab, Notice};
use crate::i18n::Lang;
use crate::widgets::bar;

const DIM: Style = Style::new().fg(Color::DarkGray);

/// Draws the whole lab into `area`.
pub fn draw(lab: &KnowledgeLab, frame: &mut Frame, area: Rect, lang: Lang) {
    if area.width < 40 || area.height < 10 {
        frame.render_widget(
            Paragraph::new(lang.pick("Terminal too small", "端末が小さすぎます")),
            area,
        );
        return;
    }
    let log_height = match area.height {
        34.. => 9,
        22.. => 6,
        _ => 4,
    };
    let [header, main, log] = Layout::vertical([
        Constraint::Length(2),
        Constraint::Min(5),
        Constraint::Length(log_height),
    ])
    .areas(area);
    draw_header(lab, frame, header, lang);
    let bar_width = if area.width >= 100 { 6 } else { 4 };
    let list_width = (29 + 4 * bar_width as u16).min(area.width / 2 + 6);
    let [list, side] =
        Layout::horizontal([Constraint::Length(list_width), Constraint::Min(10)]).areas(main);
    draw_list(lab, frame, list, lang, bar_width);
    draw_side(lab, frame, side, lang, area.height < 30);
    draw_log(lab, frame, log, lang);
}

fn draw_header(lab: &KnowledgeLab, frame: &mut Frame, area: Rect, lang: Lang) {
    let w = &lab.world;
    let p = &w.polities[lab.viewed];
    let fogged = lab.viewed != w.player;
    let population = if fogged {
        format!("~{:.0}", (p.population / 100.0).round() * 100.0)
    } else {
        format!("{:.0}", p.population)
    };
    let inst = if fogged {
        "?".to_string()
    } else {
        format!("{:.2}", p.institutions)
    };
    let year = w.year();
    let era = if year < 0 {
        format!("{} BCE", -year)
    } else {
        format!("{year} CE")
    };
    let mut first = vec![
        Span::styled(
            format!("{era}  "),
            Style::new().add_modifier(Modifier::BOLD),
        ),
        Span::raw(format!(
            "{} · {} · {} {} · {} {} · {} {}",
            polity_label(w, lab.viewed, lang),
            style_name(p.style, lang),
            lang.pick("pop", "人口"),
            population,
            lang.pick("inst", "制度"),
            inst,
            lang.pick("funds", "資金"),
            w.funds
        )),
    ];
    if w.isolated[lab.viewed] {
        first.push(Span::styled(
            lang.pick(" ISOLATED", " 孤立中"),
            Style::new().fg(Color::Red),
        ));
    }
    let resources = if fogged {
        "???".to_string()
    } else {
        p.resources
            .iter()
            .map(|r| resource_name(*r, lang))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let channels = w
        .channels
        .iter()
        .filter(|c| c.a == lab.viewed || c.b == lab.viewed)
        .map(|c| {
            let other = if c.a == lab.viewed { c.b } else { c.a };
            let mark = if w.channel_open(c) { "●" } else { "○" };
            format!("{}{}{:.1}", (b'A' + other as u8) as char, mark, c.leakage)
        })
        .collect::<Vec<_>>()
        .join(" ");
    let mut second = vec![Span::styled(
        format!(
            "{} {}  {} {}",
            lang.pick("Resources:", "資源:"),
            resources,
            lang.pick("Channels(leak):", "交流路(漏出):"),
            channels
        ),
        DIM,
    )];
    if lab.notice == Notice::FundRejected {
        second.push(Span::styled(
            lang.pick(
                "  Cannot fund: no funds or already practised",
                "  資金投入不可: 資金不足か既に実践済み",
            ),
            Style::new().fg(Color::Yellow),
        ));
    }
    frame.render_widget(
        Paragraph::new(vec![Line::from(first), Line::from(second)]),
        area,
    );
}

/// Display width where non-ASCII characters count as two cells.
fn display_width(text: &str) -> usize {
    text.chars().map(|c| if c.is_ascii() { 1 } else { 2 }).sum()
}

/// Cuts text to at most `width` display cells.
fn clip(text: &str, width: usize) -> String {
    let mut used = 0;
    text.chars()
        .take_while(|c| {
            used += if c.is_ascii() { 1 } else { 2 };
            used <= width
        })
        .collect()
}

fn pad(text: &str, width: usize) -> String {
    let used = display_width(text);
    format!("{text}{}", " ".repeat(width.saturating_sub(used)))
}

fn draw_list(lab: &KnowledgeLab, frame: &mut Frame, area: Rect, lang: Lang, bar_width: usize) {
    let w = &lab.world;
    let title = format!(
        " {} — {} ",
        lang.pick("Knowledge", "知識"),
        polity_label(w, lab.viewed, lang)
    );
    let block = Block::bordered().title(title);
    let inner = block.inner(area);
    frame.render_widget(block, area);
    let visible = (inner.height as usize).saturating_sub(1).max(1);
    let start = if lab.selected < visible {
        0
    } else {
        lab.selected + 1 - visible
    };
    let mut lines = vec![list_header(lang, bar_width, lab.viewed != w.player)];
    for k in start..NODE_COUNT.min(start + visible) {
        let mut line = node_row(w, lab.viewed, k, lang, bar_width);
        if k == lab.selected {
            line = line.style(Style::new().add_modifier(Modifier::REVERSED));
        }
        lines.push(line);
    }
    frame.render_widget(Paragraph::new(lines), inner);
}

fn list_header(lang: Lang, bar_width: usize, fogged: bool) -> Line<'static> {
    let cell = |en: &'static str, ja: &'static str| {
        pad(&clip(lang.pick(en, ja), bar_width), bar_width + 1)
    };
    if fogged {
        return Line::styled(
            format!(
                "  {}{}",
                pad(lang.pick("node", "ノード"), 16),
                lang.pick("what you can observe", "観察できる範囲")
            ),
            DIM,
        );
    }
    Line::styled(
        format!(
            "  {}{}{}{}{}",
            pad(lang.pick("node", "ノード"), 16),
            cell("aware", "認知"),
            cell("code", "成文"),
            cell("tacit", "暗黙"),
            cell("body", "体化"),
        ),
        DIM,
    )
}

fn node_row(
    w: &KnowledgeWorld,
    polity: usize,
    k: usize,
    lang: Lang,
    bar_width: usize,
) -> Line<'static> {
    let state = &w.polities[polity].knowledge[k];
    let practice = w.practice(polity, k);
    if polity != w.player {
        return fogged_row(w, polity, k, lang, bar_width);
    }
    let mark = marker(w, polity, k, state);
    let name_color = if practice >= 0.3 {
        Color::Green
    } else if state.awareness >= KNOWN {
        Color::Cyan
    } else {
        Color::DarkGray
    };
    let mut spans = vec![
        Span::styled(mark.0, Style::new().fg(mark.1)),
        Span::raw(" "),
        Span::styled(pad(raw_node_name(k, lang), 16), Style::new().fg(name_color)),
    ];
    for (value, color) in [
        (state.awareness, Color::Cyan),
        (state.codified, Color::Blue),
        (state.tacit, Color::Green),
        (state.embodied, Color::Yellow),
    ] {
        spans.push(bar(value, bar_width, color));
        spans.push(Span::raw(" "));
    }
    spans.push(Span::raw(format!("{:>3.0}%", practice * 100.0)));
    Line::from(spans)
}

fn marker(w: &KnowledgeWorld, polity: usize, k: usize, state: &NodeState) -> (&'static str, Color) {
    if state.shortage {
        ("!", Color::Yellow)
    } else if !w.missing_resources(polity, k).is_empty() {
        ("x", Color::Red)
    } else if w.polities[polity].funded[k] > 0 {
        ("$", Color::Magenta)
    } else {
        (" ", Color::Reset)
    }
}

/// Row of another polity: names appear only for nodes the player knows, and only a coarse level is visible.
fn fogged_row(
    w: &KnowledgeWorld,
    polity: usize,
    k: usize,
    lang: Lang,
    bar_width: usize,
) -> Line<'static> {
    if !w.known_by_player(k) {
        return Line::styled(format!("  {}", pad("???", 16)), DIM);
    }
    let level = (w.practice(polity, k) * 3.0).round() / 3.0;
    let word = match level {
        l if l < 0.1 => lang.pick("none seen", "確認できず"),
        l if l < 0.5 => lang.pick("rudimentary", "初歩的"),
        l if l < 0.8 => lang.pick("established", "定着"),
        _ => lang.pick("mastered", "熟達"),
    };
    Line::from(vec![
        Span::raw("  "),
        Span::raw(pad(raw_node_name(k, lang), 16)),
        bar(level, bar_width * 2 + 1, Color::Green),
        Span::styled(format!(" {word}"), DIM),
    ])
}

fn draw_side(lab: &KnowledgeLab, frame: &mut Frame, area: Rect, lang: Lang, compact: bool) {
    let (title, lines) = if lab.show_why {
        (
            format!(" {} ", lang.pick("Why (w: info)", "理由 (w: 情報)")),
            why_lines(lab, lang, compact),
        )
    } else {
        (
            format!(
                " {} ",
                lang.pick("Polity info (w: why)", "勢力情報 (w: 理由)")
            ),
            info_lines(lab, lang),
        )
    };
    frame.render_widget(
        Paragraph::new(lines)
            .block(Block::bordered().title(title))
            .wrap(Wrap { trim: false }),
        area,
    );
}

fn component_line(
    state: &NodeState,
    component: Component,
    color: Color,
    lang: Lang,
) -> Line<'static> {
    let value = state.component(component);
    Line::from(vec![
        Span::raw(pad(component_name(component, lang), 10)),
        bar(value, 10, color),
        Span::raw(format!(" {value:.2}")),
    ])
}

fn why_lines(lab: &KnowledgeLab, lang: Lang, compact: bool) -> Vec<Line<'static>> {
    let w = &lab.world;
    let k = lab.selected;
    let mut lines = Vec::new();
    if lab.viewed != w.player {
        if !w.known_by_player(k) {
            lines.push(Line::from("???"));
            lines.push(Line::styled(
                lang.pick(
                    "You do not know this exists. Awareness arrives through open channels; isolation keeps you in the dark.",
                    "存在すら知らない。認知は開いた交流路から届く。孤立すると知る機会がない。",
                ),
                DIM,
            ));
            return lines;
        }
        lines.push(Line::styled(
            lang.pick(
                "Fog: their carriers, codices and hazards are hidden. Your own position:",
                "霧: 相手の担い手・成文知・ハザードは見えない。自国の状況:",
            ),
            Style::new().fg(Color::Yellow),
        ));
    }
    lines.extend(own_lines(w, k, lang, compact));
    lines
}

fn own_lines(w: &KnowledgeWorld, k: usize, lang: Lang, compact: bool) -> Vec<Line<'static>> {
    let me = w.player;
    let def = &NODES[k];
    let state = &w.polities[me].knowledge[k];
    let mut lines = vec![Line::styled(
        format!(
            "{} ({})",
            raw_node_name(k, lang),
            field_name(def.field, lang)
        ),
        Style::new().add_modifier(Modifier::BOLD),
    )];
    if compact {
        lines.push(compact_components(state, w.practice(me, k), lang));
    } else {
        for (component, color) in [
            (Component::Awareness, Color::Cyan),
            (Component::Codified, Color::Blue),
            (Component::Tacit, Color::Green),
            (Component::Embodied, Color::Yellow),
        ] {
            lines.push(component_line(state, component, color, lang));
        }
        lines.push(Line::from(format!(
            "{} {:.2}",
            lang.pick("practice", "実践水準"),
            w.practice(me, k)
        )));
        lines.push(Line::styled(
            lang.pick(
                "= 0.60 tacit + 0.25 codified x literacy + 0.15 embodied",
                "= 0.60 暗黙 + 0.25 成文x識字 + 0.15 体化",
            ),
            DIM,
        ));
    }
    lines.extend(hard_lines(w, k, lang));
    lines.extend(soft_lines(w, k, lang));
    if state.tacit >= 0.02 {
        lines.extend(maintenance_lines(w, k, lang));
    } else {
        lines.extend(hazard_lines(w, k, lang, compact));
    }
    lines
}

fn compact_components(state: &NodeState, practice: f64, lang: Lang) -> Line<'static> {
    Line::from(format!(
        "{} {:.2} {} {:.2} {} {:.2} {} {:.2} → {:.2}",
        lang.pick("aw", "認"),
        state.awareness,
        lang.pick("co", "成"),
        state.codified,
        lang.pick("ta", "暗"),
        state.tacit,
        lang.pick("bo", "体"),
        state.embodied,
        practice
    ))
}

fn hard_lines(w: &KnowledgeWorld, k: usize, lang: Lang) -> Vec<Line<'static>> {
    let me = w.player;
    let hard = NODES[k].hard;
    if hard.is_empty() {
        return vec![Line::styled(
            lang.pick("Hard needs: none", "物理的必須条件: なし"),
            DIM,
        )];
    }
    let mut spans = vec![Span::styled(
        lang.pick("Hard needs: ", "物理的必須条件: "),
        DIM,
    )];
    for &r in hard {
        let access = w.access(me, r);
        let (mark, color, how) = if w.polities[me].resources.contains(&r) {
            ("✓", Color::Green, lang.pick("own", "自領"))
        } else if access >= 0.5 {
            ("✓", Color::Yellow, lang.pick("trade", "交易"))
        } else {
            ("✗", Color::Red, lang.pick("none", "なし"))
        };
        spans.push(Span::styled(
            format!("{mark} {} ({how}) ", resource_name(r, lang)),
            Style::new().fg(color),
        ));
    }
    vec![Line::from(spans)]
}

fn soft_lines(w: &KnowledgeWorld, k: usize, lang: Lang) -> Vec<Line<'static>> {
    let me = w.player;
    let mut lines = Vec::new();
    for &(j, weight) in NODES[k].soft {
        let s = w.practice(me, j);
        lines.push(Line::from(format!(
            "  {} {} {:.2}^{:.1} = {:.2}",
            lang.pick("needs", "前提"),
            raw_node_name(j, lang),
            s,
            weight,
            s.powf(weight)
        )));
    }
    lines
}

fn maintenance_lines(w: &KnowledgeWorld, k: usize, lang: Lang) -> Vec<Line<'static>> {
    let me = w.player;
    let b = w.practice_breakdown(me, k);
    let carriers = b.carriers_own + b.carriers_network;
    let ok = carriers >= b.required;
    let verdict = if ok {
        lang.pick("maintained", "維持される")
    } else {
        lang.pick("SHORTAGE: tacit decays", "不足: 暗黙知が減衰")
    };
    let mut lines = vec![Line::styled(
        format!(
            "{} {:.0} + {} {:.0} = {:.0} / {:.0} → {}",
            lang.pick("carriers own", "担い手 自国"),
            b.carriers_own,
            lang.pick("network", "交流"),
            b.carriers_network,
            carriers,
            b.required,
            verdict
        ),
        Style::new().fg(if ok { Color::Green } else { Color::Yellow }),
    )];
    if !b.missing.is_empty() {
        lines.push(Line::styled(
            lang.pick(
                "Resource access lost: nobody can practise it",
                "資源へのアクセスを失い、実践できない",
            ),
            Style::new().fg(Color::Red),
        ));
    }
    lines.push(origin_line(&w.polities[me].knowledge[k], lang));
    lines
}

fn origin_line(state: &NodeState, lang: Lang) -> Line<'static> {
    let text = match &state.origin {
        Some(Origin::Discovered {
            step,
            independent,
            breakdown,
        }) => format!(
            "{} {} {}: {}",
            lang.pick("Discovered at step", "発見ステップ"),
            step,
            if *independent {
                lang.pick("(independent)", "(独立)")
            } else {
                ""
            },
            hazard_formula(breakdown)
        ),
        Some(Origin::Learned { step, from }) => format!(
            "{} {} {} {}",
            lang.pick("Learned at step", "習得ステップ"),
            step,
            lang.pick("from", "元:"),
            (b'A' + *from as u8) as char
        ),
        None => lang
            .pick(
                "Origin: initial or relearned from records",
                "起源: 初期知識か記録からの再習得",
            )
            .to_string(),
    };
    Line::styled(text, DIM)
}

fn hazard_lines(w: &KnowledgeWorld, k: usize, lang: Lang, compact: bool) -> Vec<Line<'static>> {
    let b = w.hazard(w.player, k);
    let mut lines = Vec::new();
    if !compact {
        lines.push(Line::styled(
            format!(
                "{} h = {:.4}  ({:.1}%/{})",
                lang.pick("Discovery hazard", "発見ハザード"),
                b.hazard,
                b.probability * 100.0,
                lang.pick("step", "ステップ")
            ),
            Style::new().add_modifier(Modifier::BOLD),
        ));
    }
    let rows = [
        (
            lang.pick("base (calibrated)", "基礎値(補正済)"),
            format!("{:.4}", b.base),
        ),
        (
            lang.pick("readiness r", "準備度 r"),
            format!("×{:.2}", b.readiness),
        ),
        (
            lang.pick("explorers", "探究者数"),
            format!("{:.0} → ×{:.2}", b.explorers, b.explorer_factor),
        ),
        (
            lang.pick("network size", "ネットワーク規模"),
            format!("{:.0} → ×{:.2}", b.network, b.connectivity_factor),
        ),
        (
            lang.pick("institutions", "制度適合"),
            format!("×{:.2}", b.institutions),
        ),
        (
            lang.pick("existence proof", "存在証明"),
            format!("×{:.2}", b.awareness_boost),
        ),
        (lang.pick("funding", "資金"), format!("×{:.0}", b.funding)),
        (
            lang.pick("hard needs met", "物理条件"),
            format!("×{:.0}", b.suitability),
        ),
    ];
    if compact {
        lines.push(Line::from(hazard_formula(&b)));
    } else {
        for (label, value) in rows {
            lines.push(Line::from(format!("  {} {value}", pad(label, 17))));
        }
    }
    if b.readiness < 0.05 {
        lines.push(Line::styled(
            lang.pick(
                "Blocked: soft prerequisites not practised yet",
                "停滞: 前提知識がまだ実践されていない",
            ),
            Style::new().fg(Color::Yellow),
        ));
    }
    if !b.missing.is_empty() {
        let names: Vec<&str> = b.missing.iter().map(|r| resource_name(*r, lang)).collect();
        lines.push(Line::styled(
            format!(
                "{}: {}",
                lang.pick("Impossible here, missing", "ここでは不可能。不足"),
                names.join(", ")
            ),
            Style::new().fg(Color::Red),
        ));
    }
    lines
}

fn info_lines(lab: &KnowledgeLab, lang: Lang) -> Vec<Line<'static>> {
    let w = &lab.world;
    let p = &w.polities[lab.viewed];
    let profile = p.style.profile();
    let mut lines = vec![
        Line::styled(
            polity_label(w, lab.viewed, lang),
            Style::new().add_modifier(Modifier::BOLD),
        ),
        Line::from(format!(
            "{}: {}",
            lang.pick("Research style", "研究様式"),
            style_name(p.style, lang)
        )),
        Line::from(format!(
            "  {} craft {:.1} agri {:.1} learn {:.1} transp {:.1}",
            lang.pick("fit", "適合"),
            profile.fit[0],
            profile.fit[1],
            profile.fit[2],
            profile.fit[3]
        )),
        Line::from(format!(
            "  {} {:.1}  {} {:.1}  {} {:.1}  {} {:.0}%",
            lang.pick("openness", "開放性"),
            profile.openness,
            lang.pick("decay", "減衰"),
            profile.decay,
            lang.pick("codify", "成文化"),
            profile.codify,
            lang.pick("specialists", "専門職"),
            profile.specialization * 100.0
        )),
    ];
    if lab.viewed == w.player {
        lines.push(Line::from(format!(
            "{}: {:.0}  {}: {:.0}",
            lang.pick("Population", "人口"),
            p.population,
            lang.pick("workforce", "専門職数"),
            w.workforce(lab.viewed)
        )));
        lines.push(Line::from(format!(
            "{} {:.0}",
            lang.pick("Carriers per active node", "1ノードあたり担い手"),
            w.practice_breakdown(lab.viewed, 0).carriers_own
        )));
    } else {
        lines.push(Line::styled(
            lang.pick(
                "Population and workforce: estimate only",
                "人口と専門職数: 推定のみ",
            ),
            DIM,
        ));
    }
    for c in w
        .channels
        .iter()
        .filter(|c| c.a == lab.viewed || c.b == lab.viewed)
    {
        let other = if c.a == lab.viewed { c.b } else { c.a };
        lines.push(Line::from(format!(
            "{} {}: {} leak {:.2} vol {:.2}",
            lang.pick("Channel to", "交流路"),
            (b'A' + other as u8) as char,
            if w.channel_open(c) {
                lang.pick("open", "開")
            } else {
                lang.pick("cut", "断")
            },
            c.leakage,
            c.volume
        )));
    }
    lines
}

fn draw_log(lab: &KnowledgeLab, frame: &mut Frame, area: Rect, lang: Lang) {
    let block = Block::bordered().title(format!(" {} ", lang.pick("Event log", "出来事")));
    let inner = block.inner(area);
    frame.render_widget(block, area);
    let mut lines: Vec<Line> = lab
        .world
        .events
        .iter()
        .filter_map(|e| describe_event(&lab.world, e, lang))
        .map(Line::from)
        .collect();
    let keep = inner.height as usize;
    if lines.len() > keep {
        lines.drain(..lines.len() - keep);
    }
    if lines.is_empty() {
        lines.push(Line::styled(
            lang.pick("Press Space to let a century pass.", "Spaceで100年進める。"),
            DIM,
        ));
    }
    frame.render_widget(Paragraph::new(lines), inner);
}
