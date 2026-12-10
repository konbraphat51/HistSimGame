//! Four New Regimes lab: input handling and layout; each scenario draws its own body in a submodule.

mod common;
mod communal;
mod patronal;
mod segmentary;
mod warlord;

use crossterm::event::{KeyCode, KeyEvent};
use histsim_core::lab::regimes::ActionError;
use histsim_core::lab::regimes::communal::CommunalSim;
use histsim_core::lab::regimes::patronal::PatronalSim;
use histsim_core::lab::regimes::segmentary::SegmentarySim;
use histsim_core::lab::regimes::warlord::{DISTRICTS, Policy, WarlordSim};
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

use crate::i18n::Lang;
use crate::lab::Lab;

/// The four scenarios, in key order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scenario {
    /// Segmentary society (key 1).
    Segmentary,
    /// Warlord domain (key 2).
    Warlord,
    /// Patronal regime (key 3).
    Patronal,
    /// Communal federation (key 4).
    Communal,
}

impl Scenario {
    const ALL: [Scenario; 4] = [
        Scenario::Segmentary,
        Scenario::Warlord,
        Scenario::Patronal,
        Scenario::Communal,
    ];

    fn label(self, lang: Lang) -> &'static str {
        match self {
            Scenario::Segmentary => lang.pick("Segmentary", "分節社会"),
            Scenario::Warlord => lang.pick("Warlord", "軍閥領"),
            Scenario::Patronal => lang.pick("Patronal", "パトロン型体制"),
            Scenario::Communal => lang.pick("Communal", "コミューン連邦"),
        }
    }
}

/// The Four New Regimes lab.
pub struct RegimesLab {
    seed: u64,
    pub(crate) scenario: Scenario,
    pub(crate) segmentary: SegmentarySim,
    pub(crate) warlord: WarlordSim,
    pub(crate) patronal: PatronalSim,
    pub(crate) communal: CommunalSim,
    pub(crate) district: usize,
    pub(crate) client: usize,
    notice: Option<ActionError>,
}

/// Creates the lab.
pub fn create(seed: u64) -> Box<dyn Lab> {
    Box::new(RegimesLab::new(seed))
}

impl RegimesLab {
    /// Creates the lab on the segmentary-society scenario.
    pub fn new(seed: u64) -> Self {
        Self {
            seed,
            scenario: Scenario::Segmentary,
            segmentary: SegmentarySim::new(seed),
            warlord: WarlordSim::new(seed),
            patronal: PatronalSim::new(seed),
            communal: CommunalSim::new(seed),
            district: 0,
            client: 0,
            notice: None,
        }
    }

    fn restart(&mut self) {
        let seed = self.seed;
        match self.scenario {
            Scenario::Segmentary => self.segmentary = SegmentarySim::new(seed),
            Scenario::Warlord => self.warlord = WarlordSim::new(seed),
            Scenario::Patronal => self.patronal = PatronalSim::new(seed),
            Scenario::Communal => self.communal = CommunalSim::new(seed),
        }
    }

    fn record(&mut self, result: Result<(), ActionError>) {
        self.notice = result.err();
    }

    fn handle_scenario_key(&mut self, key: KeyCode) {
        let result = match self.scenario {
            Scenario::Segmentary => self.segmentary_key(key),
            Scenario::Warlord => self.warlord_key(key),
            Scenario::Patronal => self.patronal_key(key),
            Scenario::Communal => self.communal_key(key),
        };
        if let Some(result) = result {
            self.record(result);
        }
    }

    fn segmentary_key(&mut self, key: KeyCode) -> Option<Result<(), ActionError>> {
        let sim = &mut self.segmentary;
        match key {
            KeyCode::Char('m') => Some(sim.mediate()),
            KeyCode::Char('c') => Some(sim.call_allies()),
            KeyCode::Char('r') => Some(sim.retaliate()),
            KeyCode::Char('t') => Some(sim.truce()),
            _ => None,
        }
    }

    fn warlord_key(&mut self, key: KeyCode) -> Option<Result<(), ActionError>> {
        let i = self.district;
        let sim = &mut self.warlord;
        match key {
            KeyCode::Up => self.district = (i + DISTRICTS - 1) % DISTRICTS,
            KeyCode::Down => self.district = (i + 1) % DISTRICTS,
            KeyCode::Char('p') => {
                let next = match sim.districts()[i].policy {
                    Policy::Protect => Policy::Plunder,
                    Policy::Plunder => Policy::Protect,
                };
                return Some(sim.set_policy(i, next));
            }
            KeyCode::Char('a') => sim.set_all(Policy::Protect),
            KeyCode::Char('x') => sim.set_all(Policy::Plunder),
            KeyCode::Char('+') | KeyCode::Char('=') => sim.adjust_rate(0.05),
            KeyCode::Char('-') => sim.adjust_rate(-0.05),
            KeyCode::Char(' ') => return Some(sim.step()),
            _ => {}
        }
        None
    }

    fn patronal_key(&mut self, key: KeyCode) -> Option<Result<(), ActionError>> {
        let n = histsim_core::lab::regimes::patronal::CLIENTS;
        let i = self.client;
        match key {
            KeyCode::Up => self.client = (i + n - 1) % n,
            KeyCode::Down => self.client = (i + 1) % n,
            KeyCode::Char('+') | KeyCode::Char('=') => {
                return Some(self.patronal.adjust_access(i, 1));
            }
            KeyCode::Char('-') => return Some(self.patronal.adjust_access(i, -1)),
            KeyCode::Char('t') => return Some(self.patronal.extend_term()),
            KeyCode::Char(' ') => return Some(self.patronal.step()),
            _ => {}
        }
        None
    }

    fn communal_key(&mut self, key: KeyCode) -> Option<Result<(), ActionError>> {
        let sim = &mut self.communal;
        match key {
            KeyCode::Left => sim.adjust_proposal(-0.1),
            KeyCode::Right => sim.adjust_proposal(0.1),
            KeyCode::Enter => return Some(sim.propose()),
            KeyCode::Char('m') => sim.cycle_market(),
            KeyCode::Char('b') => return Some(sim.buy_machinery()),
            KeyCode::Char('a') => return Some(sim.buy_arms()),
            KeyCode::Char(' ') => return Some(sim.step()),
            _ => {}
        }
        None
    }

    fn notice_text(&self, lang: Lang) -> Option<&'static str> {
        self.notice.map(|n| match n {
            ActionError::Finished => lang.pick(
                "The scenario is over: n plays again.",
                "シナリオは終了。nでもう一度。",
            ),
            ActionError::NotApplicable => lang.pick("That is not possible now.", "今はできない。"),
            ActionError::AlreadyDone => {
                lang.pick("Already done this turn.", "今ターンは実行済み。")
            }
            ActionError::Short => lang.pick(
                "Not enough of the needed resource.",
                "必要な資源が足りない。",
            ),
            ActionError::Rejected => lang.pick(
                "The congress rejected it (see the log).",
                "議会が否決した(ログ参照)。",
            ),
        })
    }

    fn draw_tabs(&self, frame: &mut Frame, area: Rect, lang: Lang) {
        let mut spans = Vec::new();
        for (i, scenario) in Scenario::ALL.iter().enumerate() {
            let style = if *scenario == self.scenario {
                Style::new()
                    .fg(Color::Black)
                    .bg(Color::Cyan)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::new().fg(Color::Gray)
            };
            spans.push(Span::styled(
                format!(" {} {} ", i + 1, scenario.label(lang)),
                style,
            ));
            spans.push(Span::raw(" "));
        }
        frame.render_widget(Paragraph::new(Line::from(spans)), area);
    }
}

impl Lab for RegimesLab {
    fn id(&self) -> &'static str {
        "regimes"
    }

    fn title(&self, lang: Lang) -> &'static str {
        lang.pick("Four New Regimes", "新しい4体制")
    }

    fn summary(&self, lang: Lang) -> &'static str {
        lang.pick(
            "Four one-minute scenarios: feel each new archetype's dilemma and binding stock instead of reading about it.",
            "4つの1分シナリオ: 新しい体制ごとのジレンマと束縛する資源を、読むのではなく体で感じる。",
        )
    }

    fn design_docs(&self) -> &'static [&'static str] {
        &["Docs/Design/StagesAndSystems.md"]
    }

    fn keys(&self, lang: Lang) -> Vec<(&'static str, &'static str)> {
        let mut keys = Vec::new();
        match self.scenario {
            Scenario::Segmentary => keys.extend([
                ("c", lang.pick("call allies", "同盟を呼ぶ")),
                ("m", lang.pick("mediate", "調停")),
                ("r", lang.pick("retaliate", "報復")),
                ("t", lang.pick("truce", "休戦")),
            ]),
            Scenario::Warlord => keys.extend([
                ("Space", lang.pick("season", "1季進める")),
                ("↑↓", lang.pick("district", "地区")),
                ("p", lang.pick("plunder/protect", "略奪/保護")),
                ("+/-", lang.pick("tax", "税率")),
                ("a/x", lang.pick("all protect/plunder", "全保護/全略奪")),
            ]),
            Scenario::Patronal => keys.extend([
                ("Space", lang.pick("season", "1季進める")),
                ("↑↓", lang.pick("client", "庇護民")),
                ("+/-", lang.pick("access", "アクセス")),
                ("t", lang.pick("extend term", "任期延長")),
            ]),
            Scenario::Communal => keys.extend([
                ("Space", lang.pick("season", "1季進める")),
                ("←→", lang.pick("sharing", "分配率")),
                ("Enter", lang.pick("propose", "提案")),
                ("m", lang.pick("market", "市場販売")),
                ("b/a", lang.pick("machines/arms", "機械/武器")),
            ]),
        }
        keys.push(("1-4", lang.pick("regime", "体制")));
        keys.push(("n", lang.pick("restart", "やり直し")));
        keys
    }

    fn handle_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char(c @ '1'..='4') => {
                self.scenario = Scenario::ALL[c as usize - '1' as usize];
                self.notice = None;
            }
            KeyCode::Char('n') => {
                self.restart();
                self.notice = None;
            }
            code => self.handle_scenario_key(code),
        }
    }

    fn draw(&self, frame: &mut Frame, area: Rect, lang: Lang) {
        let premise = match self.scenario {
            Scenario::Segmentary => segmentary::premise(),
            Scenario::Warlord => warlord::premise(),
            Scenario::Patronal => patronal::premise(),
            Scenario::Communal => communal::premise(),
        };
        let header = common::header_height(&premise, area.width, lang);
        let log_height = if area.height >= 34 { 9 } else { 6 };
        let [tabs, head, body, log] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Length(header),
            Constraint::Min(4),
            Constraint::Length(log_height),
        ])
        .areas(area);
        self.draw_tabs(frame, tabs, lang);
        common::draw_header(frame, head, &premise, lang);
        let (events, summary) = match self.scenario {
            Scenario::Segmentary => {
                segmentary::draw(frame, body, &self.segmentary, lang);
                (
                    self.segmentary.log(),
                    self.segmentary
                        .finished()
                        .then(|| self.segmentary.summary()),
                )
            }
            Scenario::Warlord => {
                warlord::draw(frame, body, &self.warlord, self.district, lang);
                (
                    self.warlord.log(),
                    self.warlord.finished().then(|| self.warlord.summary()),
                )
            }
            Scenario::Patronal => {
                patronal::draw(frame, body, &self.patronal, self.client, lang);
                (
                    self.patronal.log(),
                    self.patronal.finished().then(|| self.patronal.summary()),
                )
            }
            Scenario::Communal => {
                communal::draw(frame, body, &self.communal, lang);
                (
                    self.communal.log(),
                    self.communal.finished().then(|| self.communal.summary()),
                )
            }
        };
        common::draw_log(frame, log, events, summary, self.notice_text(lang), lang);
    }
}
