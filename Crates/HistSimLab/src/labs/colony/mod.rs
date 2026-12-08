//! Space Colony lab: governing colonies across light-years by charter, delayed orders and stale news.

mod charter_view;
mod main_view;
mod text;
mod trade_view;

use crossterm::event::{KeyCode, KeyEvent};
use histsim_core::lab::colony::{
    ClauseRow, ColonyWorld, FoundError, OrderError, OrderKind, SITES, Status,
};
use ratatui::Frame;
use ratatui::layout::Rect;

use crate::i18n::Lang;
use crate::lab::Lab;

/// Which screen is shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mode {
    /// Colony list, detail and message queue.
    Main,
    /// Charter editor for the next founding.
    Charter,
    /// Interstellar trade calculator.
    Trade,
}

/// Feedback for the player's last action, localized at draw time.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Notice {
    None,
    Founded {
        site: usize,
        landfall: f64,
    },
    AlreadyFounded,
    OrderSent {
        site: usize,
        kind: OrderKind,
        arrive: f64,
    },
    OrderBlocked(OrderError),
}

/// The lab: model plus view state.
struct ColonyLab {
    world: ColonyWorld,
    selected: usize,
    order_index: usize,
    god_view: bool,
    mode: Mode,
    editor_row: usize,
    trade_rate_percent: f64,
    notice: Notice,
}

/// Creates the lab.
pub fn create(seed: u64) -> Box<dyn Lab> {
    Box::new(ColonyLab {
        world: ColonyWorld::new(seed),
        selected: 1,
        order_index: 0,
        god_view: false,
        mode: Mode::Main,
        editor_row: 0,
        trade_rate_percent: 5.0,
        notice: Notice::None,
    })
}

impl ColonyLab {
    fn select(&mut self, delta: isize) {
        let count = SITES.len() as isize;
        self.selected = (self.selected as isize + delta).rem_euclid(count) as usize;
    }

    fn found_selected(&mut self) {
        self.notice = match self.world.found_colony(self.selected) {
            Ok(landfall) => Notice::Founded {
                site: self.selected,
                landfall,
            },
            Err(FoundError::AlreadyFounded) => Notice::AlreadyFounded,
        };
        if matches!(
            self.world.colonies[self.selected].status,
            Status::InTransit { .. }
        ) {
            self.mode = Mode::Main;
        }
    }

    fn issue_order(&mut self) {
        let kind = OrderKind::ALL[self.order_index];
        self.notice = match self.world.issue_order(self.selected, kind) {
            Ok(arrive) => Notice::OrderSent {
                site: self.selected,
                kind,
                arrive,
            },
            Err(error) => Notice::OrderBlocked(error),
        };
    }

    fn cycle_order(&mut self, delta: isize) {
        let count = OrderKind::ALL.len() as isize;
        self.order_index = (self.order_index as isize + delta).rem_euclid(count) as usize;
    }

    fn handle_main_key(&mut self, code: KeyCode) {
        match code {
            KeyCode::Char(' ') => self.world.advance_year(),
            KeyCode::Char('f') => self.world.advance_years(10),
            KeyCode::Up => self.select(-1),
            KeyCode::Down => self.select(1),
            KeyCode::Left => self.cycle_order(-1),
            KeyCode::Right => self.cycle_order(1),
            KeyCode::Char('o') => self.issue_order(),
            KeyCode::Char('n') => self.found_selected(),
            KeyCode::Char('c') => self.mode = Mode::Charter,
            KeyCode::Char('t') => self.mode = Mode::Trade,
            KeyCode::Char('g') => self.god_view = !self.god_view,
            _ => {}
        }
        if code != KeyCode::Char('o') && code != KeyCode::Char('n') {
            self.notice = Notice::None;
        }
    }

    fn handle_charter_key(&mut self, code: KeyCode) {
        let rows = ClauseRow::ALL.len() + 1;
        match code {
            KeyCode::Up => self.editor_row = (self.editor_row + rows - 1) % rows,
            KeyCode::Down => self.editor_row = (self.editor_row + 1) % rows,
            KeyCode::Left | KeyCode::Right => {
                let delta = if code == KeyCode::Left { -1 } else { 1 };
                match ClauseRow::ALL.get(self.editor_row) {
                    Some(row) => self.world.adjust_draft(*row, delta),
                    None => self.world.adjust_draft_beta(delta),
                }
            }
            KeyCode::Char('[') => self.select(-1),
            KeyCode::Char(']') => self.select(1),
            KeyCode::Char('n') => self.found_selected(),
            KeyCode::Char('c') | KeyCode::Enter => self.mode = Mode::Main,
            _ => {}
        }
    }

    fn handle_trade_key(&mut self, code: KeyCode) {
        match code {
            KeyCode::Up => self.select(-1),
            KeyCode::Down => self.select(1),
            KeyCode::Left => self.trade_rate_percent = (self.trade_rate_percent - 0.5).max(0.0),
            KeyCode::Right => self.trade_rate_percent = (self.trade_rate_percent + 0.5).min(15.0),
            KeyCode::Char('[') => self.world.adjust_draft_beta(-1),
            KeyCode::Char(']') => self.world.adjust_draft_beta(1),
            KeyCode::Char('t') | KeyCode::Enter => self.mode = Mode::Main,
            _ => {}
        }
    }
}

impl Lab for ColonyLab {
    fn id(&self) -> &'static str {
        "colony"
    }

    fn title(&self, lang: Lang) -> &'static str {
        lang.pick("Space Colony", "宇宙植民地")
    }

    fn summary(&self, lang: Lang) -> &'static str {
        lang.pick(
            "Rule by charter across light-years: orders arrive late, news is stale, colonies drift",
            "光年を隔てた憲章統治：命令は遅れて届き、情報は古く、植民地は自立へ漂う",
        )
    }

    fn design_docs(&self) -> &'static [&'static str] {
        &[
            "Docs/Design/SpaceAndXenology.md",
            "Docs/Design/LegalCode.md",
            "Docs/Design/EraProgression.md",
        ]
    }

    fn keys(&self, lang: Lang) -> Vec<(&'static str, &'static str)> {
        vec![
            ("Space", lang.pick("+1 year", "+1年")),
            ("↑↓", lang.pick("colony", "植民地")),
            ("o", lang.pick("send order", "命令送信")),
            ("n", lang.pick("found", "建設")),
            ("c", lang.pick("charter", "憲章")),
            ("t", lang.pick("trade", "交易")),
            ("f", lang.pick("+10 years", "+10年")),
            ("g", lang.pick("god view", "神の視点")),
            ("←→", lang.pick("order type / adjust", "命令種別/調整")),
            (
                "[ ]",
                lang.pick(
                    "ship speed (trade) / site (charter)",
                    "船速(交易)/候補地(憲章)",
                ),
            ),
        ]
    }

    fn handle_key(&mut self, key: KeyEvent) {
        match self.mode {
            Mode::Main => self.handle_main_key(key.code),
            Mode::Charter => self.handle_charter_key(key.code),
            Mode::Trade => self.handle_trade_key(key.code),
        }
    }

    fn draw(&self, frame: &mut Frame, area: Rect, lang: Lang) {
        match self.mode {
            Mode::Main => main_view::draw(self, frame, area, lang),
            Mode::Charter => charter_view::draw(self, frame, area, lang),
            Mode::Trade => trade_view::draw(self, frame, area, lang),
        }
    }
}
