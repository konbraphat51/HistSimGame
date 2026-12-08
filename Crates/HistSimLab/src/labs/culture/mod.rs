//! Culture and Religion lab: input handling and the `Lab` implementation; drawing lives in `view`, event wording in `text`.

mod text;
mod view;

use crossterm::event::{KeyCode, KeyEvent};
use histsim_core::lab::culture::{AXIS_COUNT, CultureLab, ParamKind};
use ratatui::Frame;
use ratatui::layout::Rect;

use crate::i18n::Lang;
use crate::lab::Lab;

/// Years advanced by the fast-forward key.
const FAST_FORWARD_YEARS: u32 = 5;

/// Creates the lab.
pub fn create(seed: u64) -> Box<dyn Lab> {
    Box::new(CultureUi::new(seed))
}

/// UI state around the culture model: which pop and axis are selected.
struct CultureUi {
    lab: CultureLab,
    selected_pop: usize,
    selected_axis: usize,
}

impl CultureUi {
    fn new(seed: u64) -> Self {
        Self {
            lab: CultureLab::new(seed),
            selected_pop: 0,
            selected_axis: 1,
        }
    }

    fn move_pop(&mut self, delta: isize) {
        let count = self.lab.pops.len() as isize;
        self.selected_pop = (self.selected_pop as isize + delta).rem_euclid(count) as usize;
    }

    fn move_axis(&mut self, delta: isize) {
        let count = AXIS_COUNT as isize;
        self.selected_axis = (self.selected_axis as isize + delta).rem_euclid(count) as usize;
    }
}

impl Lab for CultureUi {
    fn id(&self) -> &'static str {
        "culture"
    }

    fn title(&self, lang: Lang) -> &'static str {
        lang.pick("Culture and Religion", "文化と宗教")
    }

    fn summary(&self, lang: Lang) -> &'static str {
        lang.pick(
            "Culture is a distribution that drifts and is contaminated by contact; propaganda hides discontent until it collapses at once",
            "文化は分布であり、伝達と接触で変わる。プロパガンダは不満を隠すが、ある時一斉に崩れる",
        )
    }

    fn design_docs(&self) -> &'static [&'static str] {
        &[
            "Docs/Design/CultureAndReligion.md",
            "Docs/Design/InterRegimeExchange.md",
        ]
    }

    fn keys(&self, lang: Lang) -> Vec<(&'static str, &'static str)> {
        vec![
            ("Space", lang.pick("year", "1年進める")),
            ("g", lang.pick("5 years", "5年")),
            ("↑↓", lang.pick("pop", "集団")),
            ("←→", lang.pick("axis", "軸")),
            ("p", lang.pick("propaganda", "宣伝")),
            ("r/R", lang.pick("repression +/-", "弾圧 +/-")),
            ("t/T", lang.pick("trade +/-", "交易 +/-")),
            ("x", lang.pick("shock", "ショック")),
            ("v", lang.pick("survey", "調査")),
            ("e", lang.pick("elite conv.", "エリート転向")),
            ("c/b", lang.pick("conform./prestige", "同調/威信")),
        ]
    }

    fn handle_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char(' ') => self.lab.step(),
            KeyCode::Char('g') => (0..FAST_FORWARD_YEARS).for_each(|_| self.lab.step()),
            KeyCode::Up => self.move_pop(-1),
            KeyCode::Down => self.move_pop(1),
            KeyCode::Left => self.move_axis(-1),
            KeyCode::Right => self.move_axis(1),
            KeyCode::Char('p') => self.lab.toggle_propaganda(),
            KeyCode::Char('r') => self.lab.change_repression(1),
            KeyCode::Char('R') => self.lab.change_repression(-1),
            KeyCode::Char('t') => self.lab.change_trade(1),
            KeyCode::Char('T') => self.lab.change_trade(-1),
            KeyCode::Char('x') => self.lab.trigger_shock(),
            KeyCode::Char('v') => {
                self.lab.commission_survey();
            }
            KeyCode::Char('e') => self.lab.toggle_elite_conversion(),
            KeyCode::Char('c') => self.lab.nudge_param(ParamKind::Conformity, 1),
            KeyCode::Char('C') => self.lab.nudge_param(ParamKind::Conformity, -1),
            KeyCode::Char('b') => self.lab.nudge_param(ParamKind::Prestige, 1),
            KeyCode::Char('B') => self.lab.nudge_param(ParamKind::Prestige, -1),
            _ => {}
        }
    }

    fn draw(&self, frame: &mut Frame, area: Rect, lang: Lang) {
        view::draw(
            frame,
            area,
            &self.lab,
            self.selected_pop,
            self.selected_axis,
            lang,
        );
    }
}
