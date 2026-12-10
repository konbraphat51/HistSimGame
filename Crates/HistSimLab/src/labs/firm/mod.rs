//! Firm under Host Regimes lab: input handling and state of the prototype (wording in `text`, drawing in `view`).

mod text;
mod view;

use crossterm::event::{KeyCode, KeyEvent};
use histsim_core::lab::firm::{
    Blocked, FirmSim, Host, HostSummary, RefoundError, Verb, compare_hosts,
};
use ratatui::Frame;
use ratatui::layout::Rect;

use crate::i18n::Lang;
use crate::lab::Lab;

/// Years the comparison runs (the "same plant, five games" check).
pub const COMPARE_YEARS: u32 = 20;

/// Feedback for the last action that could not be performed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Notice {
    /// A verb was refused.
    Refused(Verb, Blocked),
    /// The house cannot refound.
    Refound(RefoundError),
}

/// The Firm under Host Regimes lab.
pub struct FirmLab {
    pub(crate) sim: FirmSim,
    pub(crate) seed: u64,
    pub(crate) cursor: usize,
    pub(crate) log_scroll: usize,
    pub(crate) notice: Option<Notice>,
    pub(crate) show_compare: bool,
    pub(crate) comparison: Vec<HostSummary>,
}

/// Creates the lab.
pub fn create(seed: u64) -> Box<dyn Lab> {
    Box::new(FirmLab::new(seed))
}

impl FirmLab {
    /// Creates the lab with the house in the liberal host.
    pub fn new(seed: u64) -> Self {
        Self::with_host(seed, Host::Liberal)
    }

    fn with_host(seed: u64, host: Host) -> Self {
        Self {
            sim: FirmSim::new(seed, host),
            seed,
            cursor: 0,
            log_scroll: 0,
            notice: None,
            show_compare: false,
            comparison: Vec::new(),
        }
    }

    /// The verb under the cursor (offered or absent).
    pub(crate) fn selected_verb(&self) -> Option<Verb> {
        self.sim.verb_list().get(self.cursor).map(|(v, _)| *v)
    }

    fn switch_host(&mut self, host: Host) {
        let comparison = std::mem::take(&mut self.comparison);
        *self = Self::with_host(self.seed, host);
        self.comparison = comparison;
    }

    fn move_cursor(&mut self, delta: isize) {
        let n = self.sim.verb_list().len() as isize;
        self.cursor = (self.cursor as isize + delta).rem_euclid(n) as usize;
        self.notice = None;
    }

    fn perform(&mut self) {
        let Some(verb) = self.selected_verb() else {
            return;
        };
        self.notice = self
            .sim
            .perform(verb)
            .err()
            .map(|blocked| Notice::Refused(verb, blocked));
        self.log_scroll = 0;
    }

    fn end_year(&mut self) {
        self.sim.end_year();
        self.notice = None;
        self.log_scroll = 0;
    }

    fn toggle_compare(&mut self) {
        self.show_compare = !self.show_compare;
        if self.show_compare && self.comparison.is_empty() {
            self.comparison = compare_hosts(self.seed, COMPARE_YEARS);
        }
    }
}

impl Lab for FirmLab {
    fn id(&self) -> &'static str {
        "firm"
    }

    fn title(&self, lang: Lang) -> &'static str {
        lang.pick("Firm under Host Regimes", "ホスト体制の下の企業")
    }

    fn summary(&self, lang: Lang) -> &'static str {
        lang.pick(
            "Run the same cloth mill under five host regimes: the verbs, the binding stock and the fear change; the house outlives the entity.",
            "同じ織物工場を5つのホスト体制で経営する。動詞も拘束ストックも恐れも変わり、家は法人より長く生きる。",
        )
    }

    fn design_docs(&self) -> &'static [&'static str] {
        &[
            "Docs/Design/PlayableFirms.md",
            "Docs/Design/StagesAndSystems.md",
        ]
    }

    fn keys(&self, lang: Lang) -> Vec<(&'static str, &'static str)> {
        vec![
            ("Space", lang.pick("next year", "1年進める")),
            ("↑↓", lang.pick("verb", "動詞")),
            ("Enter", lang.pick("do verb", "実行")),
            ("1-5", lang.pick("host", "体制")),
            ("f", lang.pick("refound", "再設立")),
            ("c", lang.pick("compare", "比較")),
            ("[ ]", lang.pick("scroll log", "ログ")),
            ("r", lang.pick("restart", "最初から")),
        ]
    }

    fn handle_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char(c @ '1'..='5') => {
                self.switch_host(Host::ALL[c as usize - '1' as usize]);
            }
            KeyCode::Char('c') => self.toggle_compare(),
            KeyCode::Char('r') => self.switch_host(self.sim.host()),
            KeyCode::Up => self.move_cursor(-1),
            KeyCode::Down => self.move_cursor(1),
            KeyCode::Enter => self.perform(),
            KeyCode::Char(' ') | KeyCode::Char('n') => self.end_year(),
            KeyCode::Char('f') => {
                self.notice = self.sim.refound().err().map(Notice::Refound);
            }
            KeyCode::Char('[') => self.log_scroll = (self.log_scroll + 1).min(self.sim.log().len()),
            KeyCode::Char(']') => self.log_scroll = self.log_scroll.saturating_sub(1),
            _ => {}
        }
    }

    fn draw(&self, frame: &mut Frame, area: Rect, lang: Lang) {
        view::draw(frame, area, self, lang);
    }
}
