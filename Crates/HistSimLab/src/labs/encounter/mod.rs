//! System Encounter lab: input handling and state of the two-system exchange prototype (drawing lives in `view`).

mod describe;
mod view;

use crossterm::event::{KeyCode, KeyEvent};
use histsim_core::lab::encounter::{
    ARCHETYPE_COUNT, Archetype, Availability, BuildError, EncounterSim, PROTOCOL_COUNT, Protocol,
    SIDES,
};
use ratatui::Frame;
use ratatui::layout::Rect;

use crate::i18n::Lang;
use crate::lab::Lab;

/// Years advanced by Space.
const DECADE: u32 = 10;
/// Years advanced by `r`.
const HALF_CENTURY: u32 = 50;

/// Feedback for the last action that could not be performed or that built something.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Notice {
    /// The channel could not be opened.
    Refused(Availability),
    /// A gateway could not be built.
    BuildFailed(BuildError),
    /// Gateways were built.
    Built,
    /// There is no channel to close.
    NoChannel,
}

/// The System Encounter lab.
pub struct EncounterLab {
    pub(crate) sim: EncounterSim,
    pub(crate) focus: usize,
    pub(crate) protocol: usize,
    pub(crate) notice: Option<Notice>,
}

/// Creates the lab.
pub fn create(seed: u64) -> Box<dyn Lab> {
    Box::new(EncounterLab::new(seed))
}

impl EncounterLab {
    /// Creates the lab with a band meeting a liberal market economy.
    pub fn new(seed: u64) -> Self {
        Self {
            sim: EncounterSim::new(seed),
            focus: 0,
            protocol: Protocol::Gift.index(),
            notice: None,
        }
    }

    /// The protocol the cursor is on.
    pub(crate) fn selected_protocol(&self) -> Protocol {
        Protocol::ALL[self.protocol]
    }

    fn cycle_system(&mut self, forward: bool) {
        let current = self.sim.side(self.focus).archetype.index();
        let next = (current + if forward { 1 } else { ARCHETYPE_COUNT - 1 }) % ARCHETYPE_COUNT;
        self.sim.set_archetype(self.focus, Archetype::ALL[next]);
        self.notice = None;
    }

    fn cycle_protocol(&mut self, delta: isize) {
        let n = PROTOCOL_COUNT as isize;
        self.protocol = (self.protocol as isize + delta).rem_euclid(n) as usize;
        self.notice = None;
    }

    fn open_channel(&mut self) {
        self.notice = self
            .sim
            .open_channel(self.selected_protocol())
            .err()
            .map(Notice::Refused);
    }

    fn build_gateway(&mut self) {
        self.notice = Some(match self.sim.build_gateway(self.selected_protocol()) {
            Ok(_) => Notice::Built,
            Err(error) => Notice::BuildFailed(error),
        });
    }

    fn close_channel(&mut self) {
        self.notice = (!self.sim.close_channel()).then_some(Notice::NoChannel);
    }

    fn advance_years(&mut self, years: u32) {
        self.sim.step_years(years);
        self.notice = None;
    }
}

impl Lab for EncounterLab {
    fn id(&self) -> &'static str {
        "encounter"
    }

    fn title(&self, lang: Lang) -> &'static str {
        lang.pick("System Encounter", "体制の出会い")
    }

    fn summary(&self, lang: Lang) -> &'static str {
        lang.pick(
            "Pick any two systems in history; see how they can exchange, what upgrades it and how it fails, then watch 50 years.",
            "歴史上の任意の2体制を選び、どう交換でき、何が引き上げ、どう失敗するかを見て、50年を観察する。",
        )
    }

    fn design_docs(&self) -> &'static [&'static str] {
        &[
            "Docs/Design/StagesAndSystems.md",
            "Docs/Design/ArchetypeCatalog.md",
            "Docs/Design/InterRegimeExchange.md",
        ]
    }

    fn keys(&self, lang: Lang) -> Vec<(&'static str, &'static str)> {
        vec![
            ("Space", lang.pick("10 years", "10年")),
            ("Enter", lang.pick("open channel", "チャネル開設")),
            ("↑↓", lang.pick("system", "体制")),
            ("←→", lang.pick("protocol", "プロトコル")),
            ("Tab", lang.pick("side", "側")),
            ("[ ]", lang.pick("band", "段階")),
            ("g", lang.pick("gateway", "ゲートウェイ")),
            ("r", lang.pick("50 years", "50年")),
            ("y", lang.pick("1 year", "1年")),
            ("x", lang.pick("close", "閉鎖")),
            ("z", lang.pick("reset", "最初から")),
        ]
    }

    fn handle_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Tab | KeyCode::BackTab => self.focus = (self.focus + 1) % SIDES,
            KeyCode::Up => self.cycle_system(false),
            KeyCode::Down => self.cycle_system(true),
            KeyCode::Left => self.cycle_protocol(-1),
            KeyCode::Right => self.cycle_protocol(1),
            KeyCode::PageUp => self.cycle_protocol(-5),
            KeyCode::PageDown => self.cycle_protocol(5),
            KeyCode::Char('[') => self.sim.shift_band(self.focus, -1),
            KeyCode::Char(']') => self.sim.shift_band(self.focus, 1),
            KeyCode::Char('g') => self.build_gateway(),
            KeyCode::Enter => self.open_channel(),
            KeyCode::Char('x') => self.close_channel(),
            KeyCode::Char(' ') => self.advance_years(DECADE),
            KeyCode::Char('r') => self.advance_years(HALF_CENTURY),
            KeyCode::Char('y') => self.advance_years(1),
            KeyCode::Char('z') => {
                self.sim.reset();
                self.notice = None;
            }
            _ => {}
        }
    }

    fn draw(&self, frame: &mut Frame, area: Rect, lang: Lang) {
        view::draw(frame, area, self, lang);
    }
}
