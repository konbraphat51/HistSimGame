//! Technology lab: input handling and state; drawing lives in `draw`, wording in `text`.

mod draw;
mod text;

use crossterm::event::{KeyCode, KeyEvent};
use histsim_core::lab::knowledge::{KnowledgeWorld, NODE_COUNT};
use ratatui::Frame;
use ratatui::layout::Rect;

use crate::i18n::Lang;
use crate::lab::Lab;

/// Steps taken by the fast-forward key.
const FAST_STEPS: usize = 10;

/// Outcome of the last action, shown in the footer line.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Notice {
    None,
    FundRejected,
}

/// Playable view of the knowledge model.
pub struct KnowledgeLab {
    world: KnowledgeWorld,
    selected: usize,
    viewed: usize,
    show_why: bool,
    notice: Notice,
}

/// Creates the lab.
pub fn create(seed: u64) -> Box<dyn Lab> {
    Box::new(KnowledgeLab {
        world: KnowledgeWorld::new(seed),
        selected: 0,
        viewed: 0,
        show_why: true,
        notice: Notice::None,
    })
}

impl KnowledgeLab {
    fn step(&mut self, count: usize) {
        for _ in 0..count {
            self.world.step();
        }
    }

    fn cycle_viewed(&mut self, delta: isize) {
        let count = self.world.polities.len() as isize;
        self.viewed = (self.viewed as isize + delta).rem_euclid(count) as usize;
    }

    fn move_selection(&mut self, delta: isize) {
        self.selected = (self.selected as isize + delta).rem_euclid(NODE_COUNT as isize) as usize;
    }
}

impl Lab for KnowledgeLab {
    fn id(&self) -> &'static str {
        "knowledge"
    }

    fn title(&self, lang: Lang) -> &'static str {
        lang.pick("Technology", "技術")
    }

    fn summary(&self, lang: Lang) -> &'static str {
        lang.pick(
            "Technology is discovered where conditions allow, spreads along contacts, and is lost when a population is cut off",
            "技術は条件が整う場所で発見され、接触を通じて広まり、孤立した集団では失われる",
        )
    }

    fn design_docs(&self) -> &'static [&'static str] {
        &["Docs/Design/Technology.md"]
    }

    fn keys(&self, lang: Lang) -> Vec<(&'static str, &'static str)> {
        vec![
            ("Space", lang.pick("step", "進む")),
            ("n", lang.pick("x10", "x10")),
            ("i", lang.pick("isolate", "孤立")),
            ("p", lang.pick("plague", "疫病")),
            ("s", lang.pick("style", "様式")),
            ("f", lang.pick("fund", "資金")),
            ("w", lang.pick("why", "理由")),
            ("Tab", lang.pick("polity", "勢力")),
            ("↑↓", lang.pick("node", "選択")),
        ]
    }

    fn handle_key(&mut self, key: KeyEvent) {
        self.notice = Notice::None;
        match key.code {
            KeyCode::Char(' ') => self.step(1),
            KeyCode::Char('n') => self.step(FAST_STEPS),
            KeyCode::Up => self.move_selection(-1),
            KeyCode::Down => self.move_selection(1),
            KeyCode::Tab => self.cycle_viewed(1),
            KeyCode::BackTab => self.cycle_viewed(-1),
            KeyCode::Char('i') => self.world.toggle_isolation(self.viewed),
            KeyCode::Char('p') => self.world.plague(self.viewed),
            KeyCode::Char('s') => self.world.cycle_style(self.world.player),
            KeyCode::Char('f') => {
                if !self.world.fund(self.selected) {
                    self.notice = Notice::FundRejected;
                }
            }
            KeyCode::Char('w') => self.show_why = !self.show_why,
            _ => {}
        }
    }

    fn draw(&self, frame: &mut Frame, area: Rect, lang: Lang) {
        draw::draw(self, frame, area, lang);
    }
}
