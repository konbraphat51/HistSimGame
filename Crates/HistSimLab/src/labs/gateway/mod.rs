//! Firm as Gateway lab: input handling and state of the trading-house prototype (drawing lives in `view`).

mod describe;
mod view;

use crossterm::event::{KeyCode, KeyEvent};
use histsim_core::lab::gateway::{Blocker, GatewaySim, Outcome, ScenarioId};
use ratatui::Frame;
use ratatui::layout::Rect;

use crate::i18n::Lang;
use crate::lab::Lab;

/// The Firm as Gateway lab.
pub struct GatewayLab {
    pub(crate) sim: GatewaySim,
    seed: u64,
    pub(crate) line: usize,
    pub(crate) true_view: bool,
    pub(crate) page: usize,
    pub(crate) notice: Option<Blocker>,
}

/// Creates the lab.
pub fn create(seed: u64) -> Box<dyn Lab> {
    Box::new(GatewayLab::new(seed))
}

impl GatewayLab {
    /// Creates the lab on the first scenario.
    pub fn new(seed: u64) -> Self {
        Self {
            sim: GatewaySim::new(ScenarioId::PlanMarket, seed),
            seed,
            line: 0,
            true_view: false,
            page: 0,
            notice: None,
        }
    }

    fn switch(&mut self, scenario: ScenarioId) {
        self.sim = GatewaySim::new(scenario, self.seed);
        self.line = 0;
        self.notice = None;
    }

    fn move_line(&mut self, delta: isize) {
        let n = self.sim.spec().lines.len() as isize;
        self.line = (self.line as isize + delta).rem_euclid(n) as usize;
    }

    fn propose(&mut self) {
        self.notice = match self.sim.propose() {
            Outcome::Infeasible(blocker) => Some(blocker),
            _ => None,
        };
    }
}

impl Lab for GatewayLab {
    fn id(&self) -> &'static str {
        "gateway"
    }

    fn title(&self, lang: Lang) -> &'static str {
        lang.pick("Firm as Gateway", "ゲートウェイとしての企業")
    }

    fn summary(&self, lang: Lang) -> &'static str {
        lang.pick(
            "A trading house between two systems: each side gains in its own terms and sees the deal in its own vocabulary.",
            "異なる体制の間に立つ商家。各側は自分の物差しで得をし、自分の言葉で取引を見る。",
        )
    }

    fn design_docs(&self) -> &'static [&'static str] {
        &[
            "Docs/Design/PlayableFirms.md",
            "Docs/Design/StagesAndSystems.md",
            "Docs/Design/InterRegimeExchange.md",
        ]
    }

    fn keys(&self, lang: Lang) -> Vec<(&'static str, &'static str)> {
        vec![
            ("Enter", lang.pick("propose", "提案")),
            ("↑↓", lang.pick("line", "品目")),
            ("←→/+-", lang.pick("quantity", "数量")),
            ("v", lang.pick("true view", "真の姿")),
            ("p", lang.pick("policy", "方針")),
            ("1-3", lang.pick("scenario", "場面")),
            ("x", lang.pick("market", "市")),
            ("Space", lang.pick("pass season", "季節を送る")),
            ("c", lang.pick("clear", "空にする")),
            ("Tab", lang.pick("page", "ページ")),
        ]
    }

    fn handle_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char('1') => self.switch(ScenarioId::PlanMarket),
            KeyCode::Char('2') => self.switch(ScenarioId::BandCompany),
            KeyCode::Char('3') => self.switch(ScenarioId::ConfederationEmpire),
            KeyCode::Up => self.move_line(-1),
            KeyCode::Down => self.move_line(1),
            KeyCode::Right | KeyCode::Char('+') | KeyCode::Char('=') => {
                self.sim.adjust(self.line, 1);
                self.notice = None;
            }
            KeyCode::Left | KeyCode::Char('-') => {
                self.sim.adjust(self.line, -1);
                self.notice = None;
            }
            KeyCode::Enter => self.propose(),
            KeyCode::Char(' ') => {
                self.sim.pass_season();
                self.notice = None;
            }
            KeyCode::Char('v') => self.true_view = !self.true_view,
            KeyCode::Char('p') => self.sim.cycle_policy(),
            KeyCode::Char('x') => {
                let open = self.sim.market_closed();
                self.sim.set_market_open(open);
            }
            KeyCode::Char('c') => self.sim.clear_basket(),
            KeyCode::Tab => self.page = (self.page + 1) % 3,
            _ => {}
        }
    }

    fn draw(&self, frame: &mut Frame, area: Rect, lang: Lang) {
        view::draw(frame, area, self, lang);
    }
}
