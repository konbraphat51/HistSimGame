//! Geography and Divergence lab: lab state, key handling and view dispatch.
//! Lets the player step a world from 10,000 BC to AD 1500, run Monte Carlo seeds and ask "why here?".

mod format;
mod view_map;
mod view_montecarlo;
mod view_overview;

use crossterm::event::{KeyCode, KeyEvent};
use histsim_core::lab::divergence::{Metric, MonteCarloReport, REGION_COUNT, Sim, run_monte_carlo};
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Style};
use ratatui::text::Line;
use ratatui::widgets::Paragraph;

use crate::i18n::Lang;
use crate::lab::Lab;

/// Number of seeds in one Monte Carlo batch.
const MONTE_CARLO_RUNS: usize = 200;

/// Screens the player can cycle through with Tab.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum View {
    /// Region table with inputs or why-panel and event log.
    Overview,
    /// Coarse ASCII placement of the regions.
    Map,
    /// First-mover histograms over many seeds.
    MonteCarlo,
}

/// The divergence lab.
pub struct DivergenceLab {
    sim: Sim,
    seed: u64,
    base_seed: u64,
    view: View,
    selected: usize,
    metric: usize,
    show_why: bool,
    report: Option<MonteCarloReport>,
}

/// Creates the lab.
pub fn create(seed: u64) -> Box<dyn Lab> {
    Box::new(DivergenceLab::new(seed))
}

impl DivergenceLab {
    fn new(seed: u64) -> Self {
        Self {
            sim: Sim::new(seed, true),
            seed,
            base_seed: seed.wrapping_mul(1_000),
            view: View::Overview,
            selected: 0,
            metric: 0,
            show_why: false,
            report: None,
        }
    }

    fn metric(&self) -> Metric {
        Metric::ALL[self.metric]
    }

    fn restart(&mut self, seed: u64) {
        self.seed = seed;
        self.sim = Sim::new(seed, true);
    }

    fn step_many(&mut self, count: usize) {
        for _ in 0..count {
            self.sim.step();
        }
    }

    fn move_selection(&mut self, delta: isize) {
        self.selected = (self.selected as isize + delta).rem_euclid(REGION_COUNT as isize) as usize;
    }

    fn move_metric(&mut self, delta: isize) {
        let count = Metric::ALL.len() as isize;
        self.metric = (self.metric as isize + delta).rem_euclid(count) as usize;
    }

    fn cycle_view(&mut self) {
        self.view = match self.view {
            View::Overview => View::Map,
            View::Map => View::MonteCarlo,
            View::MonteCarlo => View::Overview,
        };
    }

    fn run_monte_carlo(&mut self) {
        self.report = Some(run_monte_carlo(self.base_seed, MONTE_CARLO_RUNS));
        self.view = View::MonteCarlo;
    }

    fn draw_status(&self, frame: &mut Frame, area: Rect, lang: Lang) {
        let leader = if self.sim.step_index() == 0 {
            "-"
        } else {
            format::region_name(lang, self.sim.leader())
        };
        let text = format!(
            " {} · {} {}/{} · {} {} · {}: {}",
            format::year_text(lang, self.sim.year()),
            lang.pick("step", "ステップ"),
            self.sim.step_index(),
            histsim_core::lab::divergence::sim::TOTAL_STEPS,
            lang.pick("seed", "シード"),
            self.seed,
            lang.pick("leader", "首位"),
            leader
        );
        frame.render_widget(
            Paragraph::new(Line::styled(text, Style::new().fg(Color::Cyan))),
            area,
        );
    }
}

impl Lab for DivergenceLab {
    fn id(&self) -> &'static str {
        "divergence"
    }

    fn title(&self, lang: Lang) -> &'static str {
        lang.pick("Geography and Divergence", "地理と分岐")
    }

    fn summary(&self, lang: Lang) -> &'static str {
        lang.pick(
            "Which continent leads varies by seed, deserts stay thin, and every outcome has a 'why here?'",
            "どの大陸が先行するかはシードで変わる。砂漠は薄いまま。どの結果にも「なぜここか」がある",
        )
    }

    fn design_docs(&self) -> &'static [&'static str] {
        &[
            "Docs/Design/GeographyAndDivergence.md",
            "Docs/Design/MapAndPopulation.md",
        ]
    }

    fn keys(&self, lang: Lang) -> Vec<(&'static str, &'static str)> {
        vec![
            ("Space", lang.pick("step 100y", "100年進める")),
            ("f", lang.pick("to AD 1500", "1500年まで")),
            ("m", lang.pick("Monte Carlo", "モンテカルロ")),
            ("Tab", lang.pick("view", "表示切替")),
            ("w", lang.pick("why panel", "なぜパネル")),
            ("↑↓", lang.pick("region", "地域")),
            ("←→", lang.pick("metric", "指標")),
            ("Enter", lang.pick("step 1000y", "1000年進める")),
            ("n", lang.pick("new seed", "新シード")),
            ("r", lang.pick("restart", "やり直し")),
        ]
    }

    fn handle_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char(' ') => self.step_many(1),
            KeyCode::Enter => self.step_many(10),
            KeyCode::Char('f') => self.step_many(200),
            KeyCode::Char('m') => self.run_monte_carlo(),
            KeyCode::Char('n') => self.restart(self.seed.wrapping_add(1)),
            KeyCode::Char('r') => self.restart(self.seed),
            KeyCode::Char('w') => self.show_why = !self.show_why,
            KeyCode::Tab => self.cycle_view(),
            KeyCode::Up | KeyCode::Char('k') => self.move_selection(-1),
            KeyCode::Down | KeyCode::Char('j') => self.move_selection(1),
            KeyCode::Left | KeyCode::Char('h') => self.move_metric(-1),
            KeyCode::Right | KeyCode::Char('l') => self.move_metric(1),
            _ => {}
        }
    }

    fn draw(&self, frame: &mut Frame, area: Rect, lang: Lang) {
        let [status, body] =
            Layout::vertical([Constraint::Length(1), Constraint::Min(0)]).areas(area);
        self.draw_status(frame, status, lang);
        match self.view {
            View::Overview => view_overview::draw(self, frame, body, lang),
            View::Map => view_map::draw(self, frame, body, lang),
            View::MonteCarlo => view_montecarlo::draw(self, frame, body, lang),
        }
    }
}
