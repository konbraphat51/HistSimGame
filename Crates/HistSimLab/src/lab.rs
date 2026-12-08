//! The `Lab` trait every experience prototype implements, plus a placeholder lab.

use std::time::Duration;

use crossterm::event::KeyEvent;
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::widgets::{Paragraph, Wrap};

use crate::i18n::Lang;

/// One playable experience prototype.
///
/// The launcher reserves Esc (back to menu), F1 (help) and F2 (language); every other key goes to the lab.
pub trait Lab {
    /// Stable identifier, e.g. `"heritage"`.
    fn id(&self) -> &'static str;
    /// Menu title.
    fn title(&self, lang: Lang) -> &'static str;
    /// One-line description of the experience the lab lets the player check.
    fn summary(&self, lang: Lang) -> &'static str;
    /// Design documents the lab prototypes, as repository paths.
    fn design_docs(&self) -> &'static [&'static str];
    /// Key bindings shown in the footer and the help overlay: (key, action).
    fn keys(&self, lang: Lang) -> Vec<(&'static str, &'static str)>;
    /// Handles a key press that the launcher did not reserve.
    fn handle_key(&mut self, key: KeyEvent);
    /// Advances real-time state; labs that are purely turn-based ignore it.
    fn advance(&mut self, _dt: Duration) {}
    /// Draws the lab into `area` (the launcher draws the title bar and footer).
    fn draw(&self, frame: &mut Frame, area: Rect, lang: Lang);
}

/// Stand-in for a lab that is not implemented yet.
pub struct PlaceholderLab {
    id: &'static str,
    title: &'static str,
    docs: &'static [&'static str],
}

impl PlaceholderLab {
    /// Creates a placeholder with an English title.
    pub fn new(id: &'static str, title: &'static str, docs: &'static [&'static str]) -> Self {
        Self { id, title, docs }
    }
}

impl Lab for PlaceholderLab {
    fn id(&self) -> &'static str {
        self.id
    }
    fn title(&self, _lang: Lang) -> &'static str {
        self.title
    }
    fn summary(&self, lang: Lang) -> &'static str {
        lang.pick("Not implemented yet", "未実装")
    }
    fn design_docs(&self) -> &'static [&'static str] {
        self.docs
    }
    fn keys(&self, _lang: Lang) -> Vec<(&'static str, &'static str)> {
        Vec::new()
    }
    fn handle_key(&mut self, _key: KeyEvent) {}
    fn draw(&self, frame: &mut Frame, area: Rect, lang: Lang) {
        let text = lang.pick(
            "This lab is not implemented yet.",
            "このラボはまだ実装されていません。",
        );
        frame.render_widget(Paragraph::new(text).wrap(Wrap { trim: true }), area);
    }
}
