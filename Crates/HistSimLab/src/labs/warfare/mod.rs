//! War and Bargaining lab: three views (battle, campaign, bargaining) over the cohesion, supply and Fearon models.

mod bargaining_view;
mod battle_view;
mod campaign_view;
mod text;

use crossterm::event::{KeyCode, KeyEvent};
use histsim_core::lab::warfare::bargaining::{Bargaining, ScenarioKind};
use histsim_core::lab::warfare::battle::{Battle, BattleScenario, Phase};
use histsim_core::lab::warfare::campaign::{Campaign, Intent, IntentKind};
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

use crate::i18n::Lang;
use crate::lab::Lab;

/// The three screens of the lab.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum View {
    /// One battle, hour by hour.
    Battle,
    /// The operational line.
    Campaign,
    /// The bargaining panel.
    Bargaining,
}

impl View {
    const ALL: [View; 3] = [View::Battle, View::Campaign, View::Bargaining];

    fn next(self) -> View {
        match self {
            View::Battle => View::Campaign,
            View::Campaign => View::Bargaining,
            View::Bargaining => View::Battle,
        }
    }

    fn title(self, lang: Lang) -> &'static str {
        match self {
            View::Battle => lang.pick("Battle", "戦闘"),
            View::Campaign => lang.pick("Campaign", "作戦"),
            View::Bargaining => lang.pick("Bargaining", "交渉"),
        }
    }
}

/// A one-line message shown under the tabs, in both languages.
type Notice = (&'static str, &'static str);

/// Lab state: the three models and the UI selection.
pub struct WarfareLab {
    seed: u64,
    view: View,
    scenario: usize,
    battle: Option<Battle>,
    battle_from_campaign: bool,
    campaign: Campaign,
    draft: Intent,
    bargaining: Bargaining,
    notice: Option<Notice>,
}

/// Creates the lab.
pub fn create(seed: u64) -> Box<dyn Lab> {
    Box::new(WarfareLab::new(seed))
}

impl WarfareLab {
    fn new(seed: u64) -> Self {
        Self {
            seed,
            view: View::Battle,
            scenario: 0,
            battle: None,
            battle_from_campaign: false,
            campaign: Campaign::new(seed),
            draft: Intent::hold_river(),
            bargaining: Bargaining::new(ScenarioKind::PrivateInformation, seed),
            notice: None,
        }
    }

    fn reset(&mut self) {
        let kind = self.bargaining.kind;
        *self = Self::new(self.seed);
        self.bargaining = Bargaining::new(kind, self.seed);
        self.notice = Some(("Reset.", "リセットしました。"));
    }

    fn step(&mut self) {
        self.notice = None;
        match self.view {
            View::Battle => self.step_battle(),
            View::Campaign => {
                if self.campaign.battle_pending {
                    self.notice = Some((
                        "Armies are in contact: press b to fight.",
                        "両軍が接触中:b で戦闘。",
                    ));
                } else {
                    self.campaign.step_day();
                }
            }
            View::Bargaining => self.bargaining.advance_year(),
        }
    }

    fn step_battle(&mut self) {
        if self.battle.is_none() {
            self.battle = Some(self.scenario_battle());
        }
        if let Some(battle) = &mut self.battle {
            battle.step();
        }
        self.apply_finished_campaign_battle();
    }

    fn scenario_battle(&self) -> Battle {
        let scenario = BattleScenario::ALL[self.scenario % BattleScenario::ALL.len()];
        Battle::new(scenario.setup(), self.seed)
    }

    fn apply_finished_campaign_battle(&mut self) {
        let finished = self
            .battle
            .as_ref()
            .is_some_and(|b| b.phase == Phase::Finished);
        if finished && self.battle_from_campaign {
            if let Some(battle) = &self.battle {
                self.campaign.apply_battle(battle);
            }
            self.battle_from_campaign = false;
        }
    }

    fn fight_battle_key(&mut self) {
        self.notice = None;
        match self.view {
            View::Bargaining => self.bargaining.fight_battle(),
            View::Battle | View::Campaign => self.fight_field_battle(),
        }
    }

    fn fight_field_battle(&mut self) {
        let running = self
            .battle
            .as_ref()
            .is_some_and(|b| b.phase != Phase::Finished);
        if running {
            if let Some(battle) = &mut self.battle {
                battle.run_to_end();
            }
            self.apply_finished_campaign_battle();
        } else if self.campaign.battle_pending {
            self.battle = self.campaign.start_battle();
            self.battle_from_campaign = true;
            self.view = View::Battle;
        } else if self.view == View::Battle {
            self.battle = Some(self.scenario_battle());
            self.battle_from_campaign = false;
        } else {
            self.notice = Some((
                "No contact: the armies are not on the same node.",
                "接触なし:両軍は同じ地点にいません。",
            ));
        }
    }

    fn adjust(&mut self, delta: i32) {
        self.notice = None;
        match self.view {
            View::Battle => {
                if self.battle_from_campaign {
                    return;
                }
                let count = BattleScenario::ALL.len();
                self.scenario = (self.scenario + count).wrapping_add_signed(delta as isize) % count;
                self.battle = None;
            }
            View::Campaign => {
                let value = self.draft.threshold + 0.1 * delta as f64;
                self.draft.threshold = value.clamp(0.4, 2.0);
            }
            View::Bargaining => self.bargaining.adjust_offer(0.02 * delta as f64),
        }
    }

    fn confirm(&mut self) {
        self.notice = None;
        match self.view {
            View::Campaign => self.campaign.send_order(self.draft),
            View::Bargaining => {
                self.bargaining.make_offer();
            }
            View::Battle => {}
        }
    }

    fn cycle_intent_or_reveal(&mut self) {
        self.notice = None;
        match self.view {
            View::Bargaining => self.bargaining.reveal(),
            _ => {
                let all = IntentKind::ALL;
                let index = all.iter().position(|k| *k == self.draft.kind).unwrap_or(0);
                self.draft.kind = all[(index + 1) % all.len()];
                self.view = View::Campaign;
            }
        }
    }
}

impl Lab for WarfareLab {
    fn id(&self) -> &'static str {
        "warfare"
    }

    fn title(&self, lang: Lang) -> &'static str {
        lang.pick("War and Bargaining", "戦争と交渉")
    }

    fn summary(&self, lang: Lang) -> &'static str {
        lang.pick(
            "Battles are lost when cohesion breaks; armies starve beyond supply; orders arrive late; war is a bargaining failure.",
            "戦闘は凝集力が崩れて決する。補給圏外で軍は飢え、命令は遅れて届く。戦争は交渉の失敗である。",
        )
    }

    fn design_docs(&self) -> &'static [&'static str] {
        &["Docs/Design/WarAndDiplomacy.md"]
    }

    fn keys(&self, lang: Lang) -> Vec<(&'static str, &'static str)> {
        let mut keys = vec![
            ("Space", lang.pick("step", "進める")),
            ("Tab", lang.pick("view", "画面")),
        ];
        match self.view {
            View::Battle => keys.extend([
                ("←→", lang.pick("scenario", "シナリオ")),
                ("b", lang.pick("fight", "戦闘")),
            ]),
            View::Campaign => keys.extend([
                ("←→", lang.pick("threshold", "しきい値")),
                ("i", lang.pick("intent", "意図")),
                ("Enter", lang.pick("send order", "命令発出")),
                ("b", lang.pick("fight", "戦闘")),
            ]),
            View::Bargaining => keys.extend([
                ("←→", lang.pick("offer", "提案額")),
                ("Enter", lang.pick("table offer", "提案する")),
                ("m", lang.pick("mobilize", "動員")),
                ("i", lang.pick("reveal info", "情報開示")),
                ("b", lang.pick("limited battle", "限定戦")),
                ("n", lang.pick("next case", "次の事例")),
            ]),
        }
        keys.push(("r", lang.pick("reset", "リセット")));
        keys
    }

    fn handle_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Tab => {
                self.view = self.view.next();
                self.notice = None;
            }
            KeyCode::Char(' ') => self.step(),
            KeyCode::Left => self.adjust(-1),
            KeyCode::Right => self.adjust(1),
            KeyCode::Enter => self.confirm(),
            KeyCode::Char('i') => self.cycle_intent_or_reveal(),
            KeyCode::Char('m') => {
                if self.view == View::Bargaining {
                    self.bargaining.mobilize();
                }
            }
            KeyCode::Char('b') => self.fight_battle_key(),
            KeyCode::Char('n') => {
                if self.view == View::Bargaining {
                    let kind = self.bargaining.kind.next();
                    self.bargaining = Bargaining::new(kind, self.seed);
                }
            }
            KeyCode::Char('r') => self.reset(),
            _ => {}
        }
    }

    fn draw(&self, frame: &mut Frame, area: Rect, lang: Lang) {
        let [tabs, notice, body] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Min(1),
        ])
        .areas(area);
        frame.render_widget(Paragraph::new(self.tab_line(lang)), tabs);
        if let Some((en, ja)) = self.notice {
            frame.render_widget(
                Paragraph::new(Span::styled(
                    lang.pick(en, ja),
                    Style::new().fg(Color::Yellow),
                )),
                notice,
            );
        }
        match self.view {
            View::Battle => battle_view::draw(self, frame, body, lang),
            View::Campaign => campaign_view::draw(self, frame, body, lang),
            View::Bargaining => bargaining_view::draw(self, frame, body, lang),
        }
    }
}

impl WarfareLab {
    fn tab_line(&self, lang: Lang) -> Line<'static> {
        let mut spans = Vec::new();
        for view in View::ALL {
            let style = if view == self.view {
                Style::new().add_modifier(Modifier::REVERSED | Modifier::BOLD)
            } else {
                Style::new().fg(Color::DarkGray)
            };
            spans.push(Span::styled(format!(" {} ", view.title(lang)), style));
            spans.push(Span::raw(" "));
        }
        Line::from(spans)
    }
}

/// A bold heading line.
fn heading(text: String) -> Line<'static> {
    Line::from(Span::styled(
        text,
        Style::new().add_modifier(Modifier::BOLD).fg(Color::Cyan),
    ))
}

/// A bar with a red marker at `threshold`, both in [0, 1].
fn marked_bar(value: f64, threshold: f64, width: usize, color: Color) -> Vec<Span<'static>> {
    let width = width.max(4);
    let filled = (value.clamp(0.0, 1.0) * width as f64).round() as usize;
    let mark = ((threshold.clamp(0.0, 1.0)) * width as f64).round() as usize;
    (0..width)
        .map(|i| {
            if i == mark.min(width - 1) {
                Span::styled("┃", Style::new().fg(Color::Red))
            } else if i < filled {
                Span::styled("█", Style::new().fg(color))
            } else {
                Span::styled("·", Style::new().fg(Color::DarkGray))
            }
        })
        .collect()
}

/// A sparkline of values in [0, 1].
fn sparkline(values: &[f64], width: usize) -> String {
    const LEVELS: [char; 8] = ['▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];
    let skip = values.len().saturating_sub(width);
    values
        .iter()
        .skip(skip)
        .map(|v| LEVELS[((v.clamp(0.0, 1.0)) * 7.0).round() as usize])
        .collect()
}
