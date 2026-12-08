//! Law and Agency lab: input handling and state of the legal-procedure prototype (drawing lives in `view`).

mod describe;
mod view;

use crossterm::event::{KeyCode, KeyEvent};
use histsim_core::lab::legal::{
    ActionError, Archetype, BargainKind, Domain, LEVEL_COUNT, LegalSim, ProposeError,
    SEASONS_PER_YEAR, Stock,
};
use ratatui::Frame;
use ratatui::layout::Rect;

use crate::i18n::Lang;
use crate::lab::Lab;

/// Pane that receives the arrow keys.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pane {
    /// Clause ladders: up/down choose the domain.
    Ladders,
    /// Procedure pipeline: up/down choose the veto player to bargain with.
    Pipeline,
    /// Stock gauges: shows the full cause breakdown.
    Stocks,
    /// Event log: up/down scroll.
    Log,
}

impl Pane {
    const ORDER: [Pane; 4] = [Pane::Ladders, Pane::Pipeline, Pane::Stocks, Pane::Log];

    fn shifted(self, forward: bool) -> Pane {
        let i = Pane::ORDER.iter().position(|p| *p == self).unwrap_or(0);
        let n = Pane::ORDER.len();
        Pane::ORDER[(i + if forward { 1 } else { n - 1 }) % n]
    }
}

/// Feedback for the last action that could not be performed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Notice {
    /// Customary polities cannot enact.
    Customary,
    /// Target equals the current law.
    NoChange,
    /// A bill is already pending.
    BillPending,
    /// There is no pending bill or no veto player to act on.
    NothingToAct,
    /// A stock cannot pay.
    Short(Stock),
}

/// The Law and Agency lab.
pub struct LegalLab {
    pub(crate) sim: LegalSim,
    pub(crate) focus: Pane,
    pub(crate) domain: usize,
    pub(crate) target: usize,
    pub(crate) manual_player: Option<(usize, usize)>,
    pub(crate) log_scroll: usize,
    pub(crate) notice: Option<Notice>,
}

/// Creates the lab.
pub fn create(seed: u64) -> Box<dyn Lab> {
    Box::new(LegalLab::new(seed))
}

impl LegalLab {
    /// Creates the lab starting as a feudal monarchy.
    pub fn new(seed: u64) -> Self {
        let mut lab = Self {
            sim: LegalSim::new(Archetype::Feudal, seed),
            focus: Pane::Ladders,
            domain: 1,
            target: 0,
            manual_player: None,
            log_scroll: 0,
            notice: None,
        };
        lab.reset_target();
        lab
    }

    pub(crate) fn selected_domain(&self) -> Domain {
        Domain::ALL[self.domain]
    }

    /// Points the target at the rung above the current law (or below at the top).
    fn reset_target(&mut self) {
        let domain = self.selected_domain();
        let here = self
            .sim
            .jure(domain)
            .unwrap_or_else(|| self.sim.facto(domain).round() as usize);
        self.target = if here + 1 < LEVEL_COUNT {
            here + 1
        } else {
            here - 1
        };
    }

    /// All (stage, player) pairs of the pending bill that can still be bargained with.
    pub(crate) fn bargain_candidates(&self) -> Vec<(usize, usize)> {
        let Some(bill) = self.sim.bill() else {
            return Vec::new();
        };
        let stages = &self.sim.spec().stages;
        (bill.stage..stages.len())
            .flat_map(|s| (0..stages[s].players.len()).map(move |p| (s, p)))
            .collect()
    }

    /// The player a bargain would address: the manual choice, else the least supportive one of the nearest stage.
    pub(crate) fn selected_player(&self) -> Option<(usize, usize)> {
        let candidates = self.bargain_candidates();
        if let Some(manual) = self.manual_player.filter(|m| candidates.contains(m)) {
            return Some(manual);
        }
        let bill = self.sim.bill()?;
        let (stage, _) = *candidates.first()?;
        let assessment = self.sim.assess(stage, bill.domain, bill.target);
        let weakest = assessment
            .players
            .iter()
            .enumerate()
            .min_by(|a, b| a.1.support.total_cmp(&b.1.support))
            .map(|(i, _)| i)?;
        Some((stage, weakest))
    }

    fn move_player_selection(&mut self, forward: bool) {
        let candidates = self.bargain_candidates();
        if candidates.is_empty() {
            return;
        }
        let current = self.selected_player();
        let i = candidates
            .iter()
            .position(|c| Some(*c) == current)
            .unwrap_or(0);
        let n = candidates.len();
        self.manual_player = Some(candidates[(i + if forward { 1 } else { n - 1 }) % n]);
    }

    fn move_domain(&mut self, delta: isize) {
        let n = Domain::ALL.len() as isize;
        self.domain = (self.domain as isize + delta).rem_euclid(n) as usize;
        self.reset_target();
    }

    fn bargain(&mut self, kind: BargainKind) {
        self.notice = match self.selected_player() {
            Some((stage, player)) => self
                .sim
                .bargain(stage, player, kind)
                .err()
                .map(action_notice),
            None => Some(Notice::NothingToAct),
        };
    }

    fn propose(&mut self) {
        self.notice = match self.sim.propose(self.selected_domain(), self.target) {
            Ok(()) => None,
            Err(ProposeError::Customary) => Some(Notice::Customary),
            Err(ProposeError::NoChange) => Some(Notice::NoChange),
            Err(ProposeError::BillPending) => Some(Notice::BillPending),
        };
        self.manual_player = None;
    }

    fn step(&mut self, seasons: u32) {
        for _ in 0..seasons {
            self.sim.step();
        }
        self.notice = None;
        self.log_scroll = 0;
        if self.sim.jure(self.selected_domain()) == Some(self.target) {
            self.reset_target();
        }
    }
}

fn action_notice(error: ActionError) -> Notice {
    match error {
        ActionError::Customary => Notice::Customary,
        ActionError::NoTarget => Notice::NothingToAct,
        ActionError::Short(stock) => Notice::Short(stock),
    }
}

impl Lab for LegalLab {
    fn id(&self) -> &'static str {
        "legal"
    }

    fn title(&self, lang: Lang) -> &'static str {
        lang.pick("Law and Agency", "法と統治能力")
    }

    fn summary(&self, lang: Lang) -> &'static str {
        lang.pick(
            "Pass a law through your regime's own procedure, then watch practice lag the statute and tension build.",
            "体制ごとの手続で法を通し、実態が条文に遅れ、緊張が高まる様子を見る。",
        )
    }

    fn design_docs(&self) -> &'static [&'static str] {
        &[
            "Docs/Design/LegalCode.md",
            "Docs/Design/RegimeSystem.md",
            "Docs/Design/ArchetypeCatalog.md",
        ]
    }

    fn keys(&self, lang: Lang) -> Vec<(&'static str, &'static str)> {
        vec![
            ("Space", lang.pick("step", "1季進める")),
            ("↑↓", lang.pick("domain/select", "分野/選択")),
            ("←→", lang.pick("target level", "目標段階")),
            ("Enter", lang.pick("propose bill", "法案提出")),
            ("b/B", lang.pick("patronage/promise", "供与/約束")),
            ("e", lang.pick("enforce", "取締り")),
            ("a", lang.pick("archetype", "体制切替")),
            ("Tab", lang.pick("pane", "ペイン")),
            ("w", lang.pick("withdraw bill", "法案撤回")),
            ("y", lang.pick("1 year", "1年進める")),
        ]
    }

    fn handle_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char(' ') => self.step(1),
            KeyCode::Char('y') => self.step(SEASONS_PER_YEAR),
            KeyCode::Tab => self.focus = self.focus.shifted(true),
            KeyCode::BackTab => self.focus = self.focus.shifted(false),
            KeyCode::Up | KeyCode::Down => {
                let down = key.code == KeyCode::Down;
                match self.focus {
                    Pane::Pipeline => self.move_player_selection(down),
                    Pane::Log => {
                        self.log_scroll = if down {
                            self.log_scroll.saturating_sub(1)
                        } else {
                            (self.log_scroll + 1).min(self.sim.log().len())
                        }
                    }
                    _ => self.move_domain(if down { 1 } else { -1 }),
                }
            }
            KeyCode::Left => self.target = self.target.saturating_sub(1),
            KeyCode::Right => self.target = (self.target + 1).min(LEVEL_COUNT - 1),
            KeyCode::Enter => self.propose(),
            KeyCode::Char('b') => self.bargain(BargainKind::Patronage),
            KeyCode::Char('B') => self.bargain(BargainKind::Promise),
            KeyCode::Char('e') => {
                self.notice = self
                    .sim
                    .enforce(self.selected_domain())
                    .err()
                    .map(action_notice);
            }
            KeyCode::Char('w') => {
                self.notice = self.sim.withdraw().err().map(action_notice);
                self.manual_player = None;
            }
            KeyCode::Char('a') => {
                self.sim.cycle_archetype();
                self.manual_player = None;
                self.notice = None;
                self.reset_target();
            }
            _ => {}
        }
    }

    fn draw(&self, frame: &mut Frame, area: Rect, lang: Lang) {
        view::draw(frame, area, self, lang);
    }
}
