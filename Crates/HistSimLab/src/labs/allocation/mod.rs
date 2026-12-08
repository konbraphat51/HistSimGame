//! Economy lab: the same economy under different allocation mixes (Economy.md §5); state, input and wiring.

mod text;
mod view;

use crossterm::event::{KeyCode, KeyEvent};
use histsim_core::lab::allocation::{Economy, GOOD_COUNT, GROUP_COUNT, Good, SolverKind};
use ratatui::Frame;
use ratatui::layout::Rect;

use crate::i18n::Lang;
use crate::lab::Lab;

/// Step of the mix and quota sliders.
const SLIDER_STEP: f64 = 0.1;
/// Ticks advanced by the fast-forward key.
const FAST_TICKS: u32 = 5;

/// The Economy lab.
pub struct AllocationLab {
    seed: u64,
    economy: Economy,
    good: usize,
    group: usize,
    mode: SolverKind,
}

impl AllocationLab {
    fn new(seed: u64) -> Self {
        Self {
            seed,
            economy: Economy::new(seed),
            good: 0,
            group: 0,
            mode: SolverKind::Market,
        }
    }

    fn selected_good(&self) -> Good {
        Good::ALL[self.good]
    }

    fn step_many(&mut self, ticks: u32) {
        for _ in 0..ticks {
            self.economy.step();
        }
    }
}

impl Lab for AllocationLab {
    fn id(&self) -> &'static str {
        "allocation"
    }

    fn title(&self, lang: Lang) -> &'static str {
        lang.pick("Economy", "経済")
    }

    fn summary(&self, lang: Lang) -> &'static str {
        lang.pick(
            "One economy, three allocation modes: monitoring limits, biased plans and queues, moving prices, dual-track arbitrage",
            "同じ経済を三つの配分様式で: 監視の限界、偏った報告と行列、動く価格、二重価格の裁定",
        )
    }

    fn design_docs(&self) -> &'static [&'static str] {
        &["Docs/Design/Economy.md", "Docs/Design/RegimeSystem.md"]
    }

    fn keys(&self, lang: Lang) -> Vec<(&'static str, &'static str)> {
        vec![
            ("Space/n", lang.pick("step / +5 steps", "1期進める / 5期")),
            (
                "1 2 3",
                lang.pick("pick rec/red/mkt", "互酬/再分配/市場を選択"),
            ),
            ("+ -", lang.pick("adjust mix", "ミックス調整")),
            ("↑↓", lang.pick("good", "財を選択")),
            ("←→", lang.pick("group", "集団を選択")),
            ("q Q", lang.pick("quota +/-", "割当 +/-")),
            ("[ ]", lang.pick("plan price -/+", "公定価格 -/+")),
            ("d", lang.pick("price regime", "価格体制")),
            ("p", lang.pick("group priority", "優先階層")),
            ("a A", lang.pick("audit +/-", "監査 +/-")),
            ("h", lang.pick("harvest shock", "不作ショック")),
            ("r", lang.pick("reset", "リセット")),
        ]
    }

    fn handle_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char(' ') => self.step_many(1),
            KeyCode::Char('n') => self.step_many(FAST_TICKS),
            KeyCode::Char('1') => self.mode = SolverKind::Reciprocity,
            KeyCode::Char('2') => self.mode = SolverKind::Redistribution,
            KeyCode::Char('3') => self.mode = SolverKind::Market,
            KeyCode::Char('+') | KeyCode::Char('=') => {
                self.economy.nudge_mix(self.mode, SLIDER_STEP)
            }
            KeyCode::Char('-') | KeyCode::Char('_') => {
                self.economy.nudge_mix(self.mode, -SLIDER_STEP)
            }
            KeyCode::Up => self.good = (self.good + GOOD_COUNT - 1) % GOOD_COUNT,
            KeyCode::Down => self.good = (self.good + 1) % GOOD_COUNT,
            KeyCode::Left => self.group = (self.group + GROUP_COUNT - 1) % GROUP_COUNT,
            KeyCode::Right => self.group = (self.group + 1) % GROUP_COUNT,
            KeyCode::Char('q') => self.economy.adjust_quota(self.selected_good(), SLIDER_STEP),
            KeyCode::Char('Q') => self
                .economy
                .adjust_quota(self.selected_good(), -SLIDER_STEP),
            KeyCode::Char(']') => self.economy.scale_plan_price(self.selected_good(), 1.1),
            KeyCode::Char('[') => self
                .economy
                .scale_plan_price(self.selected_good(), 1.0 / 1.1),
            KeyCode::Char('d') => self.economy.cycle_regime(self.selected_good()),
            KeyCode::Char('p') => self.economy.cycle_priority(self.group),
            KeyCode::Char('a') => self.economy.adjust_monitoring(1),
            KeyCode::Char('A') => self.economy.adjust_monitoring(-1),
            KeyCode::Char('h') => self.economy.harvest_shock(),
            KeyCode::Char('r') => *self = Self::new(self.seed),
            _ => {}
        }
    }

    fn draw(&self, frame: &mut Frame, area: Rect, lang: Lang) {
        view::draw(self, frame, area, lang);
    }
}

/// Creates the lab.
pub fn create(seed: u64) -> Box<dyn Lab> {
    Box::new(AllocationLab::new(seed))
}
