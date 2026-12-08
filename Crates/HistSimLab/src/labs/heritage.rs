//! Language and Heritage lab UI: language tree, lexicon comparison, sound-change log and Heritage Codex.

use crossterm::event::{KeyCode, KeyEvent};
use histsim_core::lab::heritage::cuisine::{Ancestry, Dish, Technique};
use histsim_core::lab::heritage::gap::GapRoute;
use histsim_core::lab::heritage::lexicon::{CONCEPTS, Channel, Origin, Word, concept_info};
use histsim_core::lab::heritage::phonology::RuleKind;
use histsim_core::lab::heritage::tea::{TeaRoute, run_tea_route};
use histsim_core::lab::heritage::{
    LogEntry, LogKind, TransplantMode, VALLEY_REGION, World, region_distance,
};
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Clear, Paragraph, Wrap};

use crate::i18n::Lang;
use crate::lab::Lab;

const REGIONS: [(&str, &str); 5] = [
    ("Steppe", "草原"),
    ("Forest", "森林"),
    ("Coast", "海岸"),
    ("Highland", "高地"),
    ("Maize Valley", "トウモロコシの谷"),
];

/// The four panes, in Tab order.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Pane {
    Tree,
    Lexicon,
    Log,
    Codex,
}

const PANES: [Pane; 4] = [Pane::Tree, Pane::Lexicon, Pane::Log, Pane::Codex];

/// One-line feedback on the last action, localized at draw time.
enum Notice {
    None,
    Split(usize),
    SplitFailed,
    Transplanted(usize),
    TransplantFailed,
    Crop(&'static str),
    NoCrop,
    Lime(bool),
    ModeChanged,
}

/// The playable lab.
pub struct HeritageLab {
    world: World,
    selected: usize,
    focus: Pane,
    zoom: bool,
    scroll: [u16; 4],
    show_tea: bool,
    tea: TeaRoute,
    notice: Notice,
}

/// Creates the lab.
pub fn create(seed: u64) -> Box<dyn Lab> {
    Box::new(HeritageLab {
        world: World::new(seed),
        selected: 0,
        focus: Pane::Codex,
        zoom: false,
        scroll: [0; 4],
        show_tea: false,
        tea: run_tea_route(seed),
        notice: Notice::None,
    })
}

fn pane_index(pane: Pane) -> usize {
    PANES.iter().position(|p| *p == pane).unwrap_or(0)
}

/// Display width in terminal cells (CJK and kana count double).
fn cell_width(s: &str) -> usize {
    s.chars()
        .map(|c| if (c as u32) < 0x2E80 { 1 } else { 2 })
        .sum()
}

/// Pads or truncates `s` to exactly `width` cells, always leaving one trailing space.
fn pad(s: &str, width: usize) -> String {
    let mut out = String::new();
    let mut used = 0;
    for c in s.chars() {
        let w = cell_width(&c.to_string());
        if used + w >= width {
            break;
        }
        out.push(c);
        used += w;
    }
    out.push_str(&" ".repeat(width - used));
    out
}

fn region_name(region: usize, lang: Lang) -> &'static str {
    lang.pick(REGIONS[region].0, REGIONS[region].1)
}

fn mode_name(mode: TransplantMode, lang: Lang) -> &'static str {
    match mode {
        TransplantMode::Replacement => lang.pick("Replacement", "置換"),
        TransplantMode::Arrival => lang.pick("Arrival", "到来"),
    }
}

fn rule_label(kind: RuleKind, lang: Lang) -> &'static str {
    match kind {
        RuleKind::Lenition => lang.pick("lenition", "弱化"),
        RuleKind::Palatalization => lang.pick("palatalization", "口蓋化"),
        RuleKind::FinalVowelLoss => lang.pick("final-vowel loss", "語末母音脱落"),
        RuleKind::VowelShift => lang.pick("vowel shift", "母音推移"),
        RuleKind::Voicing => lang.pick("voicing", "有声化"),
    }
}

fn route_label(route: GapRoute, lang: Lang) -> &'static str {
    match route {
        GapRoute::Borrow => lang.pick("borrowing", "借用"),
        GapRoute::Calque => lang.pick("calque", "翻訳借用"),
        GapRoute::Coinage => lang.pick("coinage", "造語"),
        GapRoute::Extension => lang.pick("extension", "意味拡張"),
    }
}

fn concept_label(id: &str, lang: Lang) -> String {
    match concept_info(id) {
        Some(info) => lang.pick(info.id, info.ja).to_string(),
        None if id.starts_with("dish:") => lang.pick("dish", "料理").to_string(),
        None => id.to_string(),
    }
}

fn origin_color(origin: &Origin) -> Color {
    match origin {
        Origin::Proto => Color::White,
        Origin::Borrowed { .. } => Color::Yellow,
        Origin::Calque { .. } | Origin::Compound { .. } => Color::Cyan,
        Origin::Extension { .. } => Color::Magenta,
    }
}

fn chain_text(word: &Word, lang: Lang) -> String {
    word.chain(&|kind| rule_label(kind, lang).to_string())
}

/// Describes how a word came to be, one level deep for compounds.
fn origin_lines(word: &Word, lang: Lang) -> Vec<String> {
    match &word.origin {
        Origin::Proto => vec![
            lang.pick("inherited from the proto-language", "祖語から継承")
                .into(),
        ],
        Origin::Borrowed {
            from,
            source_form,
            channel,
        } => {
            let via = match channel {
                Channel::Contact => lang.pick("contact", "接触"),
                Channel::Land => lang.pick("overland", "陸路"),
                Channel::Sea => lang.pick("sea", "海路"),
            };
            vec![format!(
                "{} {from} /{source_form}/ ({via}) → {} g{}",
                lang.pick("borrowed from", "借用元"),
                word.born_form,
                word.born_generation
            )]
        }
        Origin::Calque { source_form, parts } => {
            let mut lines = vec![format!(
                "{} /{source_form}/ g{}",
                lang.pick("calque of", "翻訳借用:"),
                word.born_generation
            )];
            lines.extend(part_lines(parts, lang));
            lines
        }
        Origin::Compound { parts } => {
            let mut lines = vec![format!(
                "{} g{}",
                lang.pick("compound coined", "複合語として造語"),
                word.born_generation
            )];
            lines.extend(part_lines(parts, lang));
            lines
        }
        Origin::Extension { from } => vec![format!(
            "{} '{}'",
            lang.pick("extension of the word for", "意味拡張: 元の語義"),
            concept_label(from, lang)
        )],
    }
}

fn part_lines(parts: &[(String, Word)], lang: Lang) -> Vec<String> {
    parts
        .iter()
        .map(|(concept, word)| {
            format!(
                "  + {} '{}': {}",
                word.form,
                concept_label(concept, lang),
                chain_text(word, lang)
            )
        })
        .collect()
}

fn ancestry_label(item: &Ancestry, lang: Lang) -> String {
    match item {
        Ancestry::TechniqueInherited => lang.pick("technique inherited", "技法は継承").into(),
        Ancestry::TechniqueBorrowed => lang
            .pick("technique borrowed from neighbors", "技法は近隣から借用")
            .into(),
        Ancestry::StapleLocal(c) => format!(
            "{} {}",
            lang.pick("local staple", "現地の主食"),
            concept_label(c, lang)
        ),
        Ancestry::FillingAdded(c) => format!(
            "{} {}",
            lang.pick("filling added", "具を追加"),
            concept_label(c, lang)
        ),
        Ancestry::LimeTreated => lang
            .pick("lime-treated (nixtamalized)", "石灰処理(ニシュタマル化)")
            .into(),
    }
}

fn technique_label(t: Technique, lang: Lang) -> &'static str {
    match t {
        Technique::Wrap => lang.pick("wrapped around filling", "具を包む"),
        Technique::Griddle => lang.pick("thin cake on a griddle", "鉄板で薄く焼く"),
    }
}

impl HeritageLab {
    fn name(&self, idx: usize) -> &str {
        &self.world.languages[idx].name
    }

    fn select_step(&mut self, delta: isize) {
        let order = self.world.tree_order();
        let pos = order
            .iter()
            .position(|(i, _)| *i == self.selected)
            .unwrap_or(0) as isize;
        let next = (pos + delta).clamp(0, order.len() as isize - 1) as usize;
        self.selected = order[next].0;
    }

    fn cycle_focus(&mut self) {
        self.focus = PANES[(pane_index(self.focus) + 1) % PANES.len()];
    }

    fn describe_log(&self, entry: &LogEntry, lang: Lang) -> String {
        let name = self.name(entry.language);
        let head = format!("g{:<4}{name}: ", entry.generation);
        let body = match &entry.kind {
            LogKind::SoundChange { rule, affected } => {
                let examples: Vec<String> = affected
                    .iter()
                    .take(3)
                    .map(|(_, a, b)| format!("{a}→{b}"))
                    .collect();
                format!(
                    "{} {} [{}] {}{} {}",
                    lang.pick("sound change", "音変化"),
                    rule.notation(),
                    rule_label(rule.kind(), lang),
                    affected.len(),
                    lang.pick(" words:", "語:"),
                    examples.join(" ")
                )
            }
            LogKind::Split { child } => format!(
                "{} {} ({})",
                lang.pick("split off", "分岐:"),
                self.name(*child),
                region_name(self.world.languages[*child].region, lang)
            ),
            LogKind::Transplant {
                child,
                mode,
                replaced,
            } => format!(
                "{} {} {} [{}]{}",
                lang.pick("transplanted as", "移植:"),
                self.name(*child),
                lang.pick("into the Maize Valley", "→ 谷"),
                mode_name(*mode, lang),
                if replaced.is_empty() {
                    String::new()
                } else {
                    format!(
                        " {} {}",
                        lang.pick("replaced", "置換:"),
                        replaced
                            .iter()
                            .map(|i| self.name(*i))
                            .collect::<Vec<_>>()
                            .join(",")
                    )
                }
            ),
            LogKind::Gap {
                concept,
                decision,
                form,
            } => {
                let shares: Vec<String> = decision
                    .shares
                    .iter()
                    .map(|(r, s)| format!("{} {:.0}%", route_label(*r, lang), s * 100.0))
                    .collect();
                format!(
                    "{} '{}' = {form} ← {}. {} ({}: {:.2}, {}: {:.2}, {}: {:.2})",
                    lang.pick("new word", "新語"),
                    concept_label(concept, lang),
                    route_label(decision.route, lang),
                    shares.join(" · "),
                    lang.pick("contact", "接触"),
                    decision.contact,
                    lang.pick("prestige", "威信"),
                    decision.prestige,
                    lang.pick("purism", "純化志向"),
                    decision.purism
                )
            }
            LogKind::Dish { dish } => {
                let lang_data = &self.world.languages[entry.language];
                let key = lang_data.dishes[*dish].key();
                format!(
                    "{} {}",
                    lang.pick("new dish", "新料理"),
                    lang_data.lexicon[&key].form
                )
            }
            LogKind::FillingAdded { filling } => format!(
                "{} {}",
                lang.pick("dish variant: added filling", "料理の変種: 具を追加"),
                concept_label(filling, lang)
            ),
            LogKind::LimeAdopted { auto } => lang
                .pick(
                    if *auto {
                        "lime treatment found by crisis-driven search"
                    } else {
                        "lime treatment adopted"
                    },
                    if *auto {
                        "危機対応の探索で石灰処理を発見"
                    } else {
                        "石灰処理を採用"
                    },
                )
                .into(),
            LogKind::LimeDropped => lang
                .pick("lime treatment abandoned", "石灰処理を放棄")
                .into(),
            LogKind::Pellagra { risk } => format!(
                "{} {:.0}%",
                lang.pick("PELLAGRA outbreak, risk", "ペラグラ発生 危険度"),
                risk * 100.0
            ),
        };
        format!("{head}{body}")
    }

    fn header_lines(&self, lang: Lang) -> Vec<Line<'static>> {
        let selected = &self.world.languages[self.selected];
        let status = format!(
            "{} {}  |  {} {}  |  {}: {} @ {}{}",
            lang.pick("Gen", "世代"),
            self.world.generation,
            lang.pick("transplant mode", "移植モード"),
            mode_name(self.world.mode, lang),
            lang.pick("language", "言語"),
            selected.name,
            region_name(selected.region, lang),
            if selected.alive {
                ""
            } else {
                lang.pick(" (extinct)", "（消滅）")
            }
        );
        let risk = selected.pellagra_risk();
        let second = if risk > 0.2 {
            Line::styled(
                format!(
                    "{} {:.0}%: {} {:.0}% {}",
                    lang.pick("! Pellagra risk", "! ペラグラ危険度"),
                    risk * 100.0,
                    lang.pick("maize is", "トウモロコシが食事の"),
                    selected.maize_dependence * 100.0,
                    lang.pick(
                        "of the diet, eaten without lime (alkali) treatment: niacin stays bound (l)",
                        "を占め石灰(アルカリ)処理なし: ナイアシンが吸収されない (l)"
                    )
                ),
                Style::new().fg(Color::Red).add_modifier(Modifier::BOLD),
            )
        } else {
            Line::styled(self.notice_text(lang), Style::new().fg(Color::Green))
        };
        vec![Line::raw(status), second]
    }

    fn notice_text(&self, lang: Lang) -> String {
        match &self.notice {
            Notice::None => lang
                .pick(
                    "n/Space: advance  s: split  m then t: transplant  c: new crop  l: lime  r: tea route",
                    "n/Space: 進行  s: 分岐  m→t: 移植  c: 新作物  l: 石灰  r: 茶の道",
                )
                .into(),
            Notice::Split(i) => format!("{} {}", lang.pick("Split off", "分岐しました:"), self.name(*i)),
            Notice::SplitFailed => lang.pick("Cannot split this language (extinct or limit reached)", "この言語は分岐できません").into(),
            Notice::Transplanted(i) => format!("{} {}", lang.pick("Transplanted:", "移植しました:"), self.name(*i)),
            Notice::TransplantFailed => lang.pick("Select a living language outside the Maize Valley", "谷の外の生きた言語を選んでください").into(),
            Notice::Crop(c) => format!("{} {}", lang.pick("New crop:", "新作物:"), concept_label(c, lang)),
            Notice::NoCrop => lang.pick("No unknown crops left for this language", "未知の作物はありません").into(),
            Notice::Lime(on) => lang
                .pick(if *on { "Lime treatment adopted" } else { "Lime treatment abandoned" }, if *on { "石灰処理を採用" } else { "石灰処理を放棄" })
                .into(),
            Notice::ModeChanged => format!("{} {}", lang.pick("Transplant mode:", "移植モード:"), mode_name(self.world.mode, lang)),
        }
    }

    fn tree_lines(&self, lang: Lang) -> Vec<Line<'static>> {
        let mut lines = Vec::new();
        for (idx, depth) in self.world.tree_order() {
            let l = &self.world.languages[idx];
            let mark = if idx == self.selected { "▶" } else { " " };
            let tag = match l.transplant {
                Some(mode) => format!(" [{}]", mode_name(mode, lang)),
                None => String::new(),
            };
            let text = format!(
                "{mark}{}{} {}{}  Δ{}{}",
                "  ".repeat(depth),
                l.name,
                region_name(l.region, lang),
                tag,
                l.changes,
                if l.alive { "" } else { " †" }
            );
            let mut style = Style::new();
            if !l.alive {
                style = style.fg(Color::DarkGray);
            }
            if idx == self.selected {
                style = style.add_modifier(Modifier::BOLD).fg(Color::Yellow);
            }
            lines.push(Line::styled(text, style));
        }
        let l = &self.world.languages[self.selected];
        lines.push(Line::raw(""));
        lines.push(Line::raw(format!(
            "{}: {:.2}  {}: {:.2}  {}: {:.2}",
            lang.pick("contact", "接触"),
            l.contact,
            lang.pick("prestige", "威信"),
            l.prestige,
            lang.pick("purism", "純化"),
            l.purism
        )));
        lines.push(Line::raw(format!(
            "{}: {}  ({}: {})",
            lang.pick("lime treatment", "石灰処理"),
            if l.lime {
                lang.pick("yes", "あり")
            } else {
                lang.pick("no", "なし")
            },
            lang.pick("distance to Valley", "谷までの距離"),
            region_distance(l.region, VALLEY_REGION)
        )));
        lines
    }

    fn lexicon_lines(&self, width: u16, lang: Lang) -> Vec<Line<'static>> {
        let order: Vec<usize> = self
            .world
            .tree_order()
            .into_iter()
            .map(|(i, _)| i)
            .collect();
        let columns = ((width as usize).saturating_sub(18) / 10).clamp(1, order.len());
        let pos = order.iter().position(|i| *i == self.selected).unwrap_or(0);
        let start = pos.saturating_sub(columns - 1).min(order.len() - columns);
        let shown = &order[start..start + columns];

        let mut header = vec![
            Span::raw(pad("", 10)),
            Span::styled(
                pad(lang.pick("proto", "祖語"), 8),
                Style::new().fg(Color::DarkGray),
            ),
        ];
        for &i in shown {
            let style = if i == self.selected {
                Style::new().fg(Color::Yellow).add_modifier(Modifier::BOLD)
            } else {
                Style::new().fg(Color::DarkGray)
            };
            header.push(Span::styled(pad(self.name(i), 10), style));
        }
        let mut lines = vec![Line::from(header)];
        let proto_of = |concept: &str| -> String {
            match self.world.languages[self.selected].lexicon.get(concept) {
                Some(w) if matches!(w.origin, Origin::Proto) => format!("*{}", w.born_form),
                _ => "·".into(),
            }
        };
        for info in CONCEPTS {
            let mut row = vec![
                Span::styled(
                    pad(lang.pick(info.id, info.ja), 10),
                    Style::new().fg(Color::DarkGray),
                ),
                Span::raw(pad(&proto_of(info.id), 8)),
            ];
            for &i in shown {
                let (text, color) = match self.world.languages[i].lexicon.get(info.id) {
                    Some(w) => (w.form.clone(), origin_color(&w.origin)),
                    None => ("—".to_string(), Color::DarkGray),
                };
                row.push(Span::styled(pad(&text, 10), Style::new().fg(color)));
            }
            lines.push(Line::from(row));
        }
        lines.push(Line::styled(
            lang.pick(
                "white inherited · yellow borrowed · cyan compound/calque · magenta extension",
                "白:継承 黄:借用 水色:複合/翻訳借用 紫:意味拡張",
            ),
            Style::new().fg(Color::DarkGray),
        ));
        lines
    }

    fn log_lines(&self, lang: Lang) -> Vec<Line<'static>> {
        if self.world.log.is_empty() {
            return vec![Line::raw(lang.pick(
                "No events yet: press n or Space.",
                "まだ出来事はありません。n か Space。",
            ))];
        }
        self.world
            .log
            .iter()
            .rev()
            .map(|e| {
                let color = match e.kind {
                    LogKind::Pellagra { .. } => Color::Red,
                    LogKind::Gap { .. } => Color::Yellow,
                    LogKind::SoundChange { .. } => Color::White,
                    _ => Color::Green,
                };
                Line::styled(self.describe_log(e, lang), Style::new().fg(color))
            })
            .collect()
    }

    fn dish_lines(&self, dish: &Dish, lang: Lang) -> Vec<Line<'static>> {
        let l = &self.world.languages[self.selected];
        let name = &l.lexicon[&dish.key()];
        let fillings: Vec<String> = dish
            .fillings
            .iter()
            .map(|c| concept_label(c, lang))
            .collect();
        let mut lines = vec![Line::styled(
            format!(
                "◆ {}  — {} · {} · {}: {}{}",
                name.form,
                concept_label(dish.staple, lang),
                technique_label(dish.technique, lang),
                lang.pick("filling", "具"),
                fillings.join(", "),
                if dish.treated {
                    lang.pick(" · lime-treated", " · 石灰処理")
                } else {
                    ""
                }
            ),
            Style::new().fg(Color::Yellow).add_modifier(Modifier::BOLD),
        )];
        lines.push(Line::raw(format!(
            "  {} {}",
            lang.pick("Etymology:", "語源:"),
            chain_text(name, lang)
        )));
        for text in origin_lines(name, lang) {
            lines.push(Line::styled(
                format!("    {text}"),
                Style::new().fg(origin_color(&name.origin)),
            ));
        }
        let ancestry: Vec<String> = dish
            .ancestry
            .iter()
            .map(|(a, g)| format!("{} (g{g})", ancestry_label(a, lang)))
            .collect();
        lines.push(Line::raw(format!(
            "  {} {}",
            lang.pick("Ancestry:", "系譜:"),
            ancestry.join(" × ")
        )));
        if dish.staple == "maize" && !dish.treated {
            lines.push(Line::styled(
                lang.pick(
                    "  Health: maize without lime causes pellagra",
                    "  健康: 石灰なしのトウモロコシはペラグラを招く",
                ),
                Style::new().fg(Color::Red),
            ));
        }
        lines.push(Line::raw(""));
        lines
    }

    fn codex_lines(&self, lang: Lang) -> Vec<Line<'static>> {
        let l = &self.world.languages[self.selected];
        let mut lines: Vec<Line<'static>> = l
            .dishes
            .iter()
            .rev()
            .flat_map(|d| self.dish_lines(d, lang))
            .collect();
        if let Some(maize) = l.lexicon.get("maize") {
            lines.push(Line::styled(
                format!(
                    "{} {}: {}",
                    lang.pick("Word for maize:", "トウモロコシの語:"),
                    maize.form,
                    chain_text(maize, lang)
                ),
                Style::new().fg(origin_color(&maize.origin)),
            ));
            for text in origin_lines(maize, lang) {
                lines.push(Line::raw(format!("    {text}")));
            }
        }
        lines
    }

    fn tea_lines(&self, lang: Lang) -> Vec<Line<'static>> {
        let t = &self.tea;
        let loan = |w: &Word| match &w.origin {
            Origin::Borrowed { source_form, .. } => format!("/{source_form}/ → {}", w.form),
            _ => w.form.clone(),
        };
        vec![
            Line::raw(format!("{} {}", lang.pick("Donor proto-form:", "供与言語の祖形:"), chain_text(&t.proto, lang))),
            Line::raw(format!("{} {}", lang.pick("Northern dialect (met overland):", "北方言(陸路で接触):"), chain_text(&t.north, lang))),
            Line::raw(format!("{} {}", lang.pick("Southern dialect (met by sea):", "南方言(海路で接触):"), chain_text(&t.south, lang))),
            Line::raw(""),
            Line::styled(format!("{} {}", lang.pick("Overland recipient:", "陸路の受け手:"), loan(&t.land)), Style::new().fg(Color::Yellow)),
            Line::styled(format!("{} {}", lang.pick("Maritime recipient:", "海路の受け手:"), loan(&t.sea)), Style::new().fg(Color::Yellow)),
            Line::raw(""),
            Line::raw(lang.pick(
                "One concept, two word shapes: the word fossilizes the trade route (cf. chai vs tea).",
                "同じ概念が二つの語形に: 語が交易路の化石になる(chai と tea の関係)。",
            )),
            Line::styled(lang.pick("Press r to close.", "r で閉じる。"), Style::new().fg(Color::DarkGray)),
        ]
    }

    fn draw_pane(&self, frame: &mut Frame, area: Rect, pane: Pane, lang: Lang) {
        let (title, lines) = match pane {
            Pane::Tree => (
                lang.pick("Language tree", "言語の系統樹"),
                self.tree_lines(lang),
            ),
            Pane::Lexicon => (
                lang.pick("Lexicon", "語彙の比較"),
                self.lexicon_lines(area.width, lang),
            ),
            Pane::Log => (lang.pick("Event log", "出来事ログ"), self.log_lines(lang)),
            Pane::Codex => (
                lang.pick("Heritage Codex", "継承の図鑑"),
                self.codex_lines(lang),
            ),
        };
        let border = if pane == self.focus {
            Color::Cyan
        } else {
            Color::DarkGray
        };
        let block = Block::default()
            .borders(Borders::ALL)
            .border_style(Style::new().fg(border))
            .title(title);
        let paragraph = Paragraph::new(lines)
            .block(block)
            .wrap(Wrap { trim: false })
            .scroll((self.scroll[pane_index(pane)], 0));
        frame.render_widget(paragraph, area);
    }
}

impl Lab for HeritageLab {
    fn id(&self) -> &'static str {
        "heritage"
    }

    fn title(&self, lang: Lang) -> &'static str {
        lang.pick("Language and Heritage", "言語と継承")
    }

    fn summary(&self, lang: Lang) -> &'static str {
        lang.pick(
            "A Slavic-like language lands in maize country: what do they cook, and what do they call it?",
            "スラヴ系言語がトウモロコシの国に着いたら、何を作り、何と呼ぶか。",
        )
    }

    fn design_docs(&self) -> &'static [&'static str] {
        &[
            "Docs/Design/LanguageAndHeritage.md",
            "Docs/Design/CultureAndReligion.md",
        ]
    }

    fn keys(&self, lang: Lang) -> Vec<(&'static str, &'static str)> {
        vec![
            (
                "n/Space",
                lang.pick("+1 / +10 generations", "+1 / +10 世代"),
            ),
            ("s", lang.pick("split language", "言語を分岐")),
            (
                "m",
                lang.pick("mode: Replacement/Arrival", "モード: 置換/到来"),
            ),
            ("t", lang.pick("transplant to Maize Valley", "谷へ移植")),
            ("c", lang.pick("introduce new crop", "新作物を導入")),
            ("l", lang.pick("toggle lime treatment", "石灰処理の切替")),
            ("r", lang.pick("tea route demo", "茶の道デモ")),
            ("Tab/z", lang.pick("pane / zoom", "ペイン/拡大")),
            ("↑↓ [ ]", lang.pick("select / scroll", "選択/スクロール")),
        ]
    }

    fn handle_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char('n') => self.world.advance(1),
            KeyCode::Char(' ') => self.world.advance(10),
            KeyCode::Up => self.select_step(-1),
            KeyCode::Down => self.select_step(1),
            KeyCode::Tab => self.cycle_focus(),
            KeyCode::Char('z') => self.zoom = !self.zoom,
            KeyCode::Char('r') => self.show_tea = !self.show_tea,
            KeyCode::Char('[') => {
                let i = pane_index(self.focus);
                self.scroll[i] = self.scroll[i].saturating_sub(3);
            }
            KeyCode::Char(']') => {
                let i = pane_index(self.focus);
                self.scroll[i] = self.scroll[i].saturating_add(3);
            }
            KeyCode::Char('m') => {
                self.world.mode = self.world.mode.toggled();
                self.notice = Notice::ModeChanged;
            }
            KeyCode::Char('s') => {
                self.notice = match self.world.split_language(self.selected) {
                    Some(child) => Notice::Split(child),
                    None => Notice::SplitFailed,
                };
            }
            KeyCode::Char('t') => {
                self.notice = match self.world.transplant(self.selected) {
                    Some(child) => {
                        self.selected = child;
                        self.scroll = [0; 4];
                        Notice::Transplanted(child)
                    }
                    None => Notice::TransplantFailed,
                };
            }
            KeyCode::Char('c') => {
                self.notice = match self.world.introduce_crop(self.selected) {
                    Some(concept) => Notice::Crop(concept),
                    None => Notice::NoCrop,
                };
            }
            KeyCode::Char('l') if self.world.toggle_lime(self.selected) => {
                self.notice = Notice::Lime(self.world.languages[self.selected].lime);
            }
            _ => {}
        }
    }

    fn draw(&self, frame: &mut Frame, area: Rect, lang: Lang) {
        let [header, body] =
            Layout::vertical([Constraint::Length(2), Constraint::Min(0)]).areas(area);
        frame.render_widget(Paragraph::new(self.header_lines(lang)), header);
        if self.zoom {
            self.draw_pane(frame, body, self.focus, lang);
        } else {
            let [top, bottom] =
                Layout::vertical([Constraint::Percentage(45), Constraint::Percentage(55)])
                    .areas(body);
            let [tree, lexicon] =
                Layout::horizontal([Constraint::Percentage(38), Constraint::Percentage(62)])
                    .areas(top);
            let [log, codex] =
                Layout::horizontal([Constraint::Percentage(42), Constraint::Percentage(58)])
                    .areas(bottom);
            self.draw_pane(frame, tree, Pane::Tree, lang);
            self.draw_pane(frame, lexicon, Pane::Lexicon, lang);
            self.draw_pane(frame, log, Pane::Log, lang);
            self.draw_pane(frame, codex, Pane::Codex, lang);
        }
        if self.show_tea {
            let popup = Rect {
                x: area.x + area.width / 8,
                y: area.y + area.height / 6,
                width: area.width - area.width / 4,
                height: (area.height * 2 / 3).max(3),
            };
            frame.render_widget(Clear, popup);
            let block = Block::default()
                .borders(Borders::ALL)
                .border_style(Style::new().fg(Color::Yellow))
                .title(lang.pick("The tea route", "茶の道"));
            frame.render_widget(
                Paragraph::new(self.tea_lines(lang))
                    .block(block)
                    .wrap(Wrap { trim: false }),
                popup,
            );
        }
    }
}
