//! Drawing of the Firm as Gateway lab: left system in its vocabulary, house ledger in the middle, right system.

use histsim_core::lab::gateway::{
    Appraisal, BLACK_PRICE, CLAN_NEED_VALUE, CLEARING_LIMIT, Extra, FUR_CAPACITY, INTEREST,
    KETTLE_PELTS, ScenarioId, Side,
};
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph, Wrap};

use super::GatewayLab;
use super::describe::{
    actor_name, band_names, blocker_text, event_text, house_role, line_label, policy_text,
    scenario_title, side_name, side_unit,
};
use crate::i18n::Lang;
use crate::widgets::bar;

const DIM: Style = Style::new().fg(Color::DarkGray);
const HIDDEN: Style = Style::new().fg(Color::Yellow);

/// Which part of a side panel is shown.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Part {
    All,
    Vocabulary,
    Allocation,
    Capture,
}

/// Pads `text` with spaces to `width` display cells (cuts when longer).
fn pad(text: &str, width: usize) -> String {
    let mut out = String::new();
    let mut used = 0;
    for c in text.chars() {
        let w = Span::raw(c.to_string()).width();
        if used + w > width {
            break;
        }
        out.push(c);
        used += w;
    }
    out + &" ".repeat(width.saturating_sub(used))
}

fn signed(value: f64) -> Span<'static> {
    let color = if value >= 0.0 {
        Color::Green
    } else {
        Color::Red
    };
    Span::styled(format!("{value:+.1}"), Style::new().fg(color))
}

fn dim(text: impl Into<String>) -> Line<'static> {
    Line::from(Span::styled(text.into(), DIM))
}

fn plain(text: impl Into<String>) -> Line<'static> {
    Line::from(text.into())
}

fn hidden(text: impl Into<String>) -> Line<'static> {
    Line::from(Span::styled(format!("▸ {}", text.into()), HIDDEN))
}

fn gauge(label: &str, value: f64, width: usize, color: Color) -> Line<'static> {
    Line::from(vec![
        Span::raw(format!("{label} ")),
        bar(value, width, color),
        Span::raw(format!(" {:.0}%", value * 100.0)),
    ])
}

/// Draws the whole lab.
pub fn draw(frame: &mut Frame, area: Rect, lab: &GatewayLab, lang: Lang) {
    if area.width < 24 || area.height < 8 {
        frame.render_widget(
            Paragraph::new(lang.pick("Terminal too small", "端末が小さすぎます")),
            area,
        );
        return;
    }
    let appraisal = lab.sim.appraise();
    let wide = area.width >= 100 && area.height >= 34;
    let log_height = if wide {
        8
    } else if area.height >= 20 {
        4
    } else {
        2
    };
    let [header, body, log] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Min(4),
        Constraint::Length(log_height),
    ])
    .areas(area);
    frame.render_widget(Paragraph::new(header_line(lab, lang)), header);
    if wide {
        let [left, middle, right] = Layout::horizontal([
            Constraint::Percentage(31),
            Constraint::Percentage(38),
            Constraint::Percentage(31),
        ])
        .areas(body);
        draw_side(
            frame,
            left,
            lab,
            &appraisal,
            Side::Left,
            Part::All,
            lang,
            Borders::ALL,
        );
        draw_ledger(frame, middle, lab, &appraisal, lang, Borders::ALL);
        draw_side(
            frame,
            right,
            lab,
            &appraisal,
            Side::Right,
            Part::All,
            lang,
            Borders::ALL,
        );
    } else {
        let ledger_height =
            (lab.sim.spec().lines.len() as u16 + 5).min(body.height.saturating_sub(4));
        let [top, bottom] =
            Layout::vertical([Constraint::Length(ledger_height), Constraint::Min(3)]).areas(body);
        let [left, right] =
            Layout::horizontal([Constraint::Percentage(50), Constraint::Percentage(50)])
                .areas(bottom);
        let part = match lab.page {
            0 => Part::Vocabulary,
            1 => Part::Allocation,
            _ => Part::Capture,
        };
        draw_ledger(frame, top, lab, &appraisal, lang, Borders::TOP);
        draw_side(
            frame,
            left,
            lab,
            &appraisal,
            Side::Left,
            part,
            lang,
            Borders::TOP,
        );
        draw_side(
            frame,
            right,
            lab,
            &appraisal,
            Side::Right,
            part,
            lang,
            Borders::TOP,
        );
    }
    frame.render_widget(
        Paragraph::new(log_lines(lab, lang, log_height as usize)).block(
            Block::default()
                .borders(Borders::TOP)
                .title(lang.pick(" Season log ", " 季節の記録 ")),
        ),
        log,
    );
}

fn header_line(lab: &GatewayLab, lang: Lang) -> Line<'static> {
    let view = if lab.true_view {
        lang.pick(" TRUE ", " 真の姿 ")
    } else {
        lang.pick(" seen ", " 見かけ ")
    };
    let mut spans = vec![Span::styled(
        view,
        Style::new().fg(Color::Yellow).add_modifier(Modifier::BOLD),
    )];
    for (i, id) in ScenarioId::ALL.iter().enumerate() {
        let title = scenario_title(*id, lang);
        let (text, style) = if *id == lab.sim.scenario() {
            (
                format!(" {} {title} ", i + 1),
                Style::new().fg(Color::Black).bg(Color::Cyan),
            )
        } else {
            (
                format!(" {} {} ", i + 1, title.split(':').next().unwrap_or(title)),
                DIM,
            )
        };
        spans.push(Span::styled(text, style));
    }
    Line::from(spans)
}

fn draw_ledger(
    frame: &mut Frame,
    area: Rect,
    lab: &GatewayLab,
    ap: &Appraisal,
    lang: Lang,
    borders: Borders,
) {
    let sim = &lab.sim;
    let id = sim.scenario();
    let title = format!(
        " {} {} · {} {:.1} ({:+.1}) ",
        lang.pick("House ledger · year", "家の帳簿 · 年"),
        sim.year() + 1,
        lang.pick("wealth", "資産"),
        sim.house().wealth,
        sim.house().last_gain
    );
    let mut lines = Vec::new();
    if borders == Borders::ALL {
        lines.push(dim(house_role(id, lang)));
    }
    for (i, spec) in sim.spec().lines.iter().enumerate() {
        let selected = i == lab.line;
        let marker = if selected { "▶" } else { " " };
        let got = ap.effective.get(i).copied().unwrap_or(0.0) * (1.0 - sim.friction());
        let text = format!(
            "{marker} {} {:>3}/{:<3} → {:>5.1}",
            pad(line_label(id, i, lang), 26),
            sim.basket()[i],
            spec.max,
            got
        );
        let style = if selected {
            Style::new().add_modifier(Modifier::BOLD | Modifier::REVERSED)
        } else {
            Style::new()
        };
        lines.push(Line::from(Span::styled(text, style)));
    }
    let mut policy = format!("p {}", policy_text(sim, lang));
    if id == ScenarioId::PlanMarket && ap.house.risk > 0.0 {
        policy += &format!(
            " ({} {:.0}%)",
            lang.pick("inspection", "検査"),
            ap.house.risk * 100.0
        );
    }
    lines.push(plain(policy));
    let h = &ap.house;
    lines.push(Line::from(vec![
        Span::raw(format!(
            "{} {:+.1}",
            lang.pick("House (exact): margin", "家（正確）: 手数料"),
            h.margin
        )),
        Span::raw(match id {
            ScenarioId::PlanMarket => format!(" {} {:+.1}", lang.pick("black", "闇"), h.illicit),
            ScenarioId::BandCompany => {
                format!(" {} {:+.1}", lang.pick("interest", "利子"), h.interest)
            }
            ScenarioId::ConfederationEmpire => String::new(),
        }),
        Span::raw(format!(
            " {} -{:.1} = ",
            lang.pick("licence", "免許"),
            h.licence
        )),
        signed(h.gain),
    ]));
    if let Some(blocker) = ap.blocker.or(lab.notice) {
        lines.push(Line::from(Span::styled(
            blocker_text(blocker, lang),
            Style::new().fg(Color::Red),
        )));
    } else if lab.true_view {
        lines.push(verdict_line(lab, ap, lang));
    } else {
        lines.push(dim(lang.pick(
            "Partners' verdicts are hidden: read the estimates ±σ, then Enter",
            "相手の可否は見えない。推定値±σを読んで Enter",
        )));
    }
    let a = lab.sim.knowledge(Side::Left);
    let b = lab.sim.knowledge(Side::Right);
    lines.push(dim(format!(
        "{} {:.0}% / {:.0}%  σ {:.0}% / {:.0}%",
        lang.pick("Knowledge of partner", "相手の知識"),
        a * 100.0,
        b * 100.0,
        sim.sigma_relative(Side::Left) * 100.0,
        sim.sigma_relative(Side::Right) * 100.0
    )));
    if borders == Borders::ALL {
        lines.push(Line::default());
        lines.extend(preview_lines(lab, ap, lang));
    }
    frame.render_widget(
        Paragraph::new(lines)
            .wrap(Wrap { trim: false })
            .block(Block::default().borders(borders).title(title)),
        area,
    );
}

/// Shows the contamination formula with this basket's numbers, one line per side.
fn preview_lines(lab: &GatewayLab, ap: &Appraisal, lang: Lang) -> Vec<Line<'static>> {
    let sim = &lab.sim;
    let id = sim.scenario();
    let mut lines = vec![dim(lang.pick(
        "Why allocation moves: Δa = κ × V/V_dom × (a_partner − a_self) × (1 − q)",
        "配分が動く理由: Δa = κ × V/V_dom × (相手 − 自分) × (1 − q)",
    ))];
    for side in Side::BOTH {
        let i = side.index();
        let delta = ap.projection.allocation_delta[i];
        let k = (0..3)
            .max_by(|a, b| delta[*a].abs().total_cmp(&delta[*b].abs()))
            .unwrap_or(2);
        let relative = (ap.projection.volume[i] / sim.spec().domestic_volume[i]).min(1.0);
        let gap = sim.allocation(side.other())[k] - sim.allocation(side)[k];
        let name = side_name(id, side, lang);
        let short: String = name
            .chars()
            .take_while(|c| *c != '（' && *c != '(')
            .collect();
        lines.push(plain(format!(
            "{}: {:.2} × {:.2} × {:+.2} × {:.2} = {:+.1}pp",
            short.trim_end(),
            sim.spec().kappa,
            relative,
            gap,
            1.0 - sim.quarantine(),
            delta[k] * 100.0
        )));
    }
    lines.push(dim(lang.pick(
        "Preview if this basket were traded; q is the gateway's quarantine.",
        "このかごが成立した場合の予測。q はゲートウェイの隔離度。",
    )));
    lines
}

fn verdict_line(lab: &GatewayLab, ap: &Appraisal, lang: Lang) -> Line<'static> {
    let id = lab.sim.scenario();
    let mut spans = Vec::new();
    for side in Side::BOTH {
        let s = &ap.sides[side.index()];
        let (word, color) = if s.accepts {
            (lang.pick("accepts", "受諾"), Color::Green)
        } else {
            (lang.pick("refuses", "拒否"), Color::Red)
        };
        let name = side_name(id, side, lang);
        let short: String = name
            .chars()
            .take_while(|c| *c != '（' && *c != '(')
            .collect();
        spans.push(Span::raw(format!("{}: ", short.trim_end())));
        spans.push(Span::styled(format!("{word}  "), Style::new().fg(color)));
    }
    Line::from(spans)
}

#[allow(clippy::too_many_arguments)]
fn draw_side(
    frame: &mut Frame,
    area: Rect,
    lab: &GatewayLab,
    ap: &Appraisal,
    side: Side,
    part: Part,
    lang: Lang,
    borders: Borders,
) {
    let id = lab.sim.scenario();
    let mut lines = Vec::new();
    if matches!(part, Part::All | Part::Vocabulary) {
        lines.extend(gain_lines(lab, ap, side, lang));
        lines.extend(vocabulary(lab, ap, side, lang));
    }
    if matches!(part, Part::All | Part::Allocation) {
        lines.extend(allocation_lines(lab, side, lang, area.width));
    }
    if matches!(part, Part::All | Part::Capture) {
        lines.extend(capture_lines(lab, side, lang));
    }
    let page = if part == Part::All {
        String::new()
    } else {
        format!(" ({}/3 Tab)", lab.page + 1)
    };
    let title = format!(" {}{page} ", side_name(id, side, lang));
    frame.render_widget(
        Paragraph::new(lines)
            .wrap(Wrap { trim: false })
            .block(Block::default().borders(borders).title(title)),
        area,
    );
}

fn gain_lines(lab: &GatewayLab, ap: &Appraisal, side: Side, lang: Lang) -> Vec<Line<'static>> {
    let id = lab.sim.scenario();
    let s = &ap.sides[side.index()];
    let unit = side_unit(id, side, lang);
    if !lab.true_view {
        return vec![Line::from(vec![
            Span::raw(lang.pick("Its gain (est.): ", "その利得（推定）: ")),
            signed(s.estimate),
            Span::raw(format!(" ±{:.1} {unit}", s.sigma)),
        ])];
    }
    let st = &s.strategic;
    vec![
        Line::from(vec![
            Span::styled("▸ ", HIDDEN),
            Span::raw(lang.pick("true gain ", "真の利得 ")),
            signed(s.gain),
            Span::raw(format!(" {unit}")),
        ]),
        hidden(format!(
            "S: {} {:+.1} {} {:+.1} {} {:+.1} {} {:+.1} = {:+.1}",
            lang.pick("dep", "依存"),
            st.dependency,
            lang.pick("contam", "浸透"),
            st.contamination,
            lang.pick("rank", "威信"),
            st.prestige,
            lang.pick("share", "分配"),
            st.sharing,
            s.gain + st.total()
        )),
    ]
}

fn vocabulary(lab: &GatewayLab, ap: &Appraisal, side: Side, lang: Lang) -> Vec<Line<'static>> {
    let sim = &lab.sim;
    match (sim.extra(), side) {
        (Extra::Plan(p), Side::Left) => {
            let mut v = vec![
                gauge(
                    lang.pick("Tool shortage", "工作機械の不足"),
                    p.shortage,
                    8,
                    Color::Red,
                ),
                plain(format!(
                    "{} {:.0}",
                    lang.pick("Hard-currency reserve:", "外貨準備:"),
                    p.reserve
                )),
                plain(format!(
                    "{} {:.1}",
                    lang.pick("Plan priority of one tool:", "工作機械1台の計画優先度:"),
                    sim.unit_value(1, Side::Left)
                )),
                plain(format!(
                    "{} {:.1}",
                    lang.pick(
                        "Tools delivered to the plan last season:",
                        "前季に計画へ届いた工作機械:"
                    ),
                    sim.last_received().get(1).copied().unwrap_or(0.0)
                )),
                plain(if p.suspended {
                    lang.pick("Licence: SUSPENDED", "免許: 停止中")
                } else {
                    lang.pick("Licence: valid", "免許: 有効")
                }),
            ];
            if lab.true_view {
                v.push(hidden(format!(
                    "{} {:.1} (+{:.1}) {} {BLACK_PRICE:.1}",
                    lang.pick("diverted", "横流し"),
                    p.diverted_total,
                    p.diverted_last,
                    lang.pick("black price", "闇値")
                )));
                v.push(hidden(format!(
                    "{} {:+.1}/{CLEARING_LIMIT:.0}",
                    lang.pick("clearing balance", "清算残高"),
                    p.imbalance
                )));
            }
            v
        }
        (Extra::Plan(p), Side::Right) => {
            let mut v = vec![
                plain(format!(
                    "{} {:.2} · {} {:.2}",
                    lang.pick("Prices: timber", "価格: 木材"),
                    sim.unit_value(0, Side::Right),
                    lang.pick("tools", "工作機械"),
                    sim.unit_value(1, Side::Right)
                )),
                gauge(
                    lang.pick("Delivery reliability", "納入の信頼性"),
                    p.reliability,
                    8,
                    Color::Cyan,
                ),
                dim(lang.pick(
                    "The cabinet never sees the plan, only deliveries.",
                    "内閣は計画を見ず、納入だけを見る。",
                )),
            ];
            if lab.true_view {
                v.push(hidden(format!(
                    "{} {:.0}%  {} {:+.1}",
                    lang.pick("plan shortage", "計画内の不足"),
                    p.shortage * 100.0,
                    lang.pick("imbalance", "不均衡"),
                    p.imbalance
                )));
            }
            v
        }
        (Extra::Band(b), Side::Left) => band_left(lab, ap, b, lang),
        (Extra::Band(b), Side::Right) => {
            let unit = b.unit.as_str();
            let mut v = vec![
                plain(format!(
                    "{} {unit}  (1 {} = 1 {unit})",
                    lang.pick("Unit of account:", "勘定単位:"),
                    lang.pick("pelt", "毛皮")
                )),
                plain(format!(
                    "{} {KETTLE_PELTS:.1} {unit} · {} {:.0}%",
                    lang.pick("Price of a kettle:", "鍋の値段:"),
                    lang.pick("interest", "利子"),
                    INTEREST * 100.0
                )),
                plain(format!(
                    "{} {:.0} {unit}",
                    lang.pick("Receivable:", "貸付残高:"),
                    b.debt
                )),
                plain(format!(
                    "{} {:.0}",
                    lang.pick("Pelts offered this season:", "今季の毛皮の提示:"),
                    ap.effective.first().copied().unwrap_or(0.0)
                )),
            ];
            if lab.true_view {
                v.push(hidden(format!(
                    "{} {:.0}/{FUR_CAPACITY:.0}  {} {:.0}",
                    lang.pick("fur animals", "毛皮動物"),
                    b.fur_stock,
                    lang.pick("last catch", "前季の捕獲"),
                    b.last_catch
                )));
            }
            v
        }
        (Extra::Steppe(s), Side::Left) => {
            let delivered = s.last_value / 3.0;
            let promised = CLAN_NEED_VALUE / 3.0;
            let mut v: Vec<Line<'static>> = s
                .clans
                .iter()
                .map(|clan| {
                    gauge(
                        &format!("{clan} {}", lang.pick("got", "受取")),
                        (delivered / promised).min(1.0),
                        6,
                        Color::Green,
                    )
                })
                .collect();
            v.push(gauge(
                lang.pick("Clans' loyalty", "氏族の忠誠"),
                s.loyalty,
                8,
                Color::Cyan,
            ));
            v.push(plain(format!(
                "{} {:.0}%",
                lang.pick("Chance the clans ride:", "氏族が略奪に出る確率:"),
                sim.raid_probability() * 100.0
            )));
            if lab.true_view {
                v.push(hidden(format!(
                    "{} {:.0}/{CLAN_NEED_VALUE:.0}",
                    lang.pick("value received last year", "前年の受取価値"),
                    s.last_value
                )));
            }
            v
        }
        (Extra::Steppe(s), Side::Right) => {
            let hawks = s.raids > 0 || sim.market_closed();
            let mut v = vec![
                plain(format!(
                    "{} {} · {} {:.0}",
                    lang.pick("Frontier: raids", "辺境: 略奪"),
                    s.raids,
                    lang.pick("damage", "被害"),
                    s.frontier_damage
                )),
                plain(if sim.market_closed() {
                    lang.pick("Border market: CLOSED", "国境市: 閉鎖")
                } else {
                    lang.pick("Border market: open", "国境市: 開放")
                }),
                plain(if hawks {
                    lang.pick(
                        "Memorials: hawks (campaign) are louder",
                        "上奏: 主戦派（遠征）が優勢",
                    )
                } else {
                    lang.pick(
                        "Memorials: doves (keep the market) prevail",
                        "上奏: 和平派（市を保つ）が優勢",
                    )
                }),
                plain(if sim.dress_on() {
                    lang.pick(
                        "Payments are dressed as gifts to a vassal",
                        "支払いは「家臣への贈り物」の体裁",
                    )
                } else {
                    lang.pick("Payments are plain trade", "支払いは通常の交易")
                }),
            ];
            if lab.true_view {
                v.push(hidden(format!(
                    "{} {:.0}%  {} {:.0}%",
                    lang.pick("clan loyalty", "氏族の忠誠"),
                    s.loyalty * 100.0,
                    lang.pick("raid risk", "略奪の確率"),
                    sim.raid_probability() * 100.0
                )));
            }
            v
        }
    }
}

fn band_left(
    lab: &GatewayLab,
    ap: &Appraisal,
    b: &histsim_core::lab::gateway::BandState,
    lang: Lang,
) -> Vec<Line<'static>> {
    let sim = &lab.sim;
    let (trader, _) = band_names(sim).unwrap_or(("?", "?"));
    let cut = 1.0 - sim.friction();
    let got = |i: usize| ap.effective.get(i).copied().unwrap_or(0.0) * cut;
    let mut v = vec![
        plain(format!("{} {trader}", lang.pick("Trader:", "交易者:"))),
        plain(format!(
            "{} {:.0} {}",
            lang.pick("He asks:", "彼が求める:"),
            ap.effective.first().copied().unwrap_or(0.0),
            lang.pick("pelts", "枚の毛皮")
        )),
        plain(format!(
            "{} {:.0} {}, {:.0} {}, {:.0} {}",
            lang.pick("He gives:", "彼が渡す:"),
            got(1),
            lang.pick("kettles", "鍋"),
            got(2),
            lang.pick("blankets", "毛布"),
            got(3),
            lang.pick("on credit", "掛けの鍋")
        )),
        plain(format!(
            "{} {trader}: {:.0} {}",
            lang.pick("Owed to", "返す義務:"),
            b.debt,
            lang.pick("pelts", "枚の毛皮")
        )),
        gauge(
            lang.pick("Hunters share", "狩人の分かち合い"),
            b.cohesion,
            8,
            Color::Green,
        ),
    ];
    if lab.true_view {
        v.push(hidden(format!(
            "{} {:.0}/{FUR_CAPACITY:.0}  {} {:.0}",
            lang.pick("fur animals", "毛皮動物"),
            b.fur_stock,
            lang.pick("takeable now", "今季とれる上限"),
            sim.deliverable_furs()
        )));
    }
    v
}

fn allocation_lines(lab: &GatewayLab, side: Side, lang: Lang, width: u16) -> Vec<Line<'static>> {
    let sim = &lab.sim;
    let names = [
        lang.pick("Reciprocity", "互酬"),
        lang.pick("Redistribution", "再分配"),
        lang.pick("Market", "市場"),
    ];
    let now = sim.allocation(side);
    let start = sim.allocation_start(side);
    let delta = sim.allocation_delta(side);
    let mut lines = vec![dim(lang.pick(
        "Allocation: now · Δ season (Δ start) pp",
        "配分: 現在 · 前季差（開始差）pp",
    ))];
    for (k, name) in names.iter().enumerate() {
        lines.push(plain(format!(
            "{name} {:.1}% {:+.1} ({:+.1})",
            now[k] * 100.0,
            delta[k] * 100.0,
            (now[k] - start[k]) * 100.0
        )));
    }
    lines.push(gauge(
        lang.pick("Dependency", "依存"),
        sim.dependency(side),
        if width > 40 { 10 } else { 6 },
        Color::Magenta,
    ));
    lines.push(plain(format!(
        "{} {:.2} · q={:.2}",
        lang.pick("Leakage in", "流入した漏洩"),
        sim.leakage(side),
        sim.quarantine()
    )));
    lines
}

fn capture_lines(lab: &GatewayLab, side: Side, lang: Lang) -> Vec<Line<'static>> {
    let sim = &lab.sim;
    let id = sim.scenario();
    let mut lines = Vec::new();
    let captured = sim.captured(side);
    let total: f64 = captured.iter().sum();
    lines.push(dim(lang.pick(
        "Gains capture (share of all gains so far)",
        "利得の帰属（これまでの利得の配分）",
    )));
    lines.push(dim(
        lang.pick("Who inside gets richer:", "内部で誰が豊かになるか:")
    ));
    for (k, c) in captured.iter().enumerate() {
        let share = if total > 0.0 { c / total } else { 0.0 };
        lines.push(Line::from(vec![
            bar(share, 6, Color::Yellow),
            Span::raw(format!(
                " {:>3.0}% {}",
                share * 100.0,
                actor_name(id, side, k, lang)
            )),
        ]));
    }
    lines
}

fn log_lines(lab: &GatewayLab, lang: Lang, rows: usize) -> Vec<Line<'static>> {
    let take = rows.saturating_sub(1).max(1);
    lab.sim
        .log()
        .iter()
        .rev()
        .take(take)
        .map(|e| plain(event_text(e, &lab.sim, lang)))
        .collect()
}
