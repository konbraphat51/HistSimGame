//! Launcher state, input routing and drawing of the menu, title bar, footer and help overlay.

use std::time::Duration;

use crossterm::event::{KeyCode, KeyEvent};
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Clear, List, ListItem, ListState, Paragraph, Wrap};

use crate::i18n::Lang;
use crate::lab::Lab;
use crate::labs;

/// Launcher application: a menu of labs and the lab currently open.
pub struct App {
    /// All labs in menu order.
    pub labs: Vec<Box<dyn Lab>>,
    /// Highlighted menu entry.
    pub selected: usize,
    /// Index of the open lab, or `None` on the menu.
    pub open: Option<usize>,
    /// Display language.
    pub lang: Lang,
    /// Whether the help overlay is shown.
    pub show_help: bool,
    /// Set when the user quits from the menu.
    pub should_quit: bool,
}

impl App {
    /// Creates the launcher with every lab seeded by `seed`.
    pub fn new(seed: u64) -> Self {
        Self::with_labs(labs::all(seed))
    }

    /// Creates the launcher with a given set of labs (used by tests).
    pub fn with_labs(labs: Vec<Box<dyn Lab>>) -> Self {
        Self {
            labs,
            selected: 0,
            open: None,
            lang: Lang::En,
            show_help: false,
            should_quit: false,
        }
    }

    /// Opens the lab with identifier `id`; returns false if there is none.
    pub fn open_lab(&mut self, id: &str) -> bool {
        match self.labs.iter().position(|lab| lab.id() == id) {
            Some(index) => {
                self.selected = index;
                self.open = Some(index);
                true
            }
            None => false,
        }
    }

    /// Routes a key press: reserved launcher keys first, then the open lab.
    pub fn handle_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::F(1) => self.show_help = !self.show_help,
            KeyCode::F(2) => self.lang = self.lang.toggled(),
            KeyCode::Esc if self.show_help => self.show_help = false,
            KeyCode::Esc if self.open.is_some() => self.open = None,
            _ => match self.open {
                Some(index) => self.labs[index].handle_key(key),
                None => self.handle_menu_key(key.code),
            },
        }
    }

    fn handle_menu_key(&mut self, code: KeyCode) {
        let count = self.labs.len();
        match code {
            KeyCode::Up | KeyCode::Char('k') => self.selected = (self.selected + count - 1) % count,
            KeyCode::Down | KeyCode::Char('j') => self.selected = (self.selected + 1) % count,
            KeyCode::Enter => self.open = Some(self.selected),
            KeyCode::Char(c) if index_of_menu_shortcut(c).is_some_and(|i| i < count) => {
                let index = index_of_menu_shortcut(c).unwrap_or_default();
                self.selected = index;
                self.open = Some(index);
            }
            KeyCode::Char('q') | KeyCode::Esc => self.should_quit = true,
            _ => {}
        }
    }

    /// Advances the open lab's real-time state.
    pub fn advance(&mut self, dt: Duration) {
        if let Some(index) = self.open {
            self.labs[index].advance(dt);
        }
    }

    /// Draws the whole screen.
    pub fn draw(&self, frame: &mut Frame) {
        let [title, body, footer] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Min(5),
            Constraint::Length(1),
        ])
        .areas(frame.area());
        let lang = self.lang;
        match self.open {
            None => {
                self.draw_bar(
                    frame,
                    title,
                    lang.pick(
                        "HistSimGame Labs — experience prototypes",
                        "HistSimGame ラボ — 体験プロトタイプ",
                    ),
                );
                self.draw_menu(frame, body);
                self.draw_footer(
                    frame,
                    footer,
                    &[
                        (
                            lang.pick("↑↓/1-9/a-c", "↑↓/1-9/a-c"),
                            lang.pick("choose", "選択"),
                        ),
                        ("Enter", lang.pick("open", "開く")),
                        ("q", lang.pick("quit", "終了")),
                    ],
                );
            }
            Some(index) => {
                let lab = &self.labs[index];
                self.draw_bar(frame, title, lab.title(lang));
                lab.draw(frame, body, lang);
                let pinned = [
                    ("F1", lang.pick("all keys", "全キー")),
                    ("Esc", lang.pick("menu", "メニュー")),
                ];
                let footer_keys = fit_footer_keys(&lab.keys(lang), &pinned, footer.width);
                self.draw_footer(frame, footer, &footer_keys);
                if self.show_help {
                    self.draw_help(frame, body, lab.as_ref());
                }
            }
        }
    }

    fn draw_bar(&self, frame: &mut Frame, area: Rect, text: &str) {
        let lang_tag = match self.lang {
            Lang::En => "EN",
            Lang::Ja => "JA",
        };
        let line = Line::from(vec![
            Span::styled(
                format!(" {text} "),
                Style::new()
                    .fg(Color::Black)
                    .bg(Color::Cyan)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                format!(
                    "  [{lang_tag}] F1 {} · F2 {}",
                    self.lang.pick("help", "ヘルプ"),
                    self.lang.pick("language", "言語")
                ),
                Style::new().fg(Color::DarkGray),
            ),
        ]);
        frame.render_widget(Paragraph::new(line), area);
    }

    fn draw_footer(&self, frame: &mut Frame, area: Rect, keys: &[(&str, &str)]) {
        // Rendering must match footer_entry_width so that fitting is exact.
        let mut spans = Vec::new();
        for (key, action) in keys {
            spans.push(Span::styled(
                format!(" {key} "),
                Style::new().fg(Color::Black).bg(Color::Gray),
            ));
            spans.push(Span::raw(format!(" {action}  ")));
        }
        frame.render_widget(Paragraph::new(Line::from(spans)), area);
    }

    fn draw_menu(&self, frame: &mut Frame, area: Rect) {
        let lang = self.lang;
        let lines_per_item = menu_lines_per_item(self.labs.len(), area.height);
        let items: Vec<ListItem> = self
            .labs
            .iter()
            .enumerate()
            .map(|(i, lab)| {
                let mut lines = vec![Line::from(Span::styled(
                    format!("{}. {}", menu_shortcut(i), lab.title(lang)),
                    Style::new().add_modifier(Modifier::BOLD),
                ))];
                // the selected entry keeps its details when the list is compact
                let detail = if i == self.selected {
                    3
                } else {
                    lines_per_item
                };
                if detail >= 2 {
                    lines.push(Line::from(Span::raw(format!("   {}", lab.summary(lang)))));
                }
                if detail >= 3 {
                    lines.push(Line::from(Span::styled(
                        format!("   {}", lab.design_docs().join(", ")),
                        Style::new().fg(Color::DarkGray),
                    )));
                }
                ListItem::new(lines)
            })
            .collect();
        let list = List::new(items)
            .block(
                Block::bordered()
                    .title(lang.pick(" Choose an aspect to experience ", " 体験する側面を選ぶ ")),
            )
            .highlight_style(Style::new().bg(Color::DarkGray))
            .highlight_symbol("▶ ");
        let mut state = ListState::default().with_selected(Some(self.selected));
        frame.render_stateful_widget(list, area, &mut state);
    }

    fn draw_help(&self, frame: &mut Frame, area: Rect, lab: &dyn Lab) {
        let lang = self.lang;
        let popup = centered(area, 70, 80);
        let mut lines = vec![
            Line::from(Span::styled(
                lab.summary(lang),
                Style::new().add_modifier(Modifier::BOLD),
            )),
            Line::raw(""),
        ];
        for (key, action) in lab.keys(lang) {
            lines.push(Line::from(vec![
                Span::styled(format!("{key:>10}  "), Style::new().fg(Color::Yellow)),
                Span::raw(action),
            ]));
        }
        lines.push(Line::raw(""));
        lines.push(Line::from(Span::styled(
            format!(
                "{}: {}",
                lang.pick("Design", "設計書"),
                lab.design_docs().join(", ")
            ),
            Style::new().fg(Color::DarkGray),
        )));
        frame.render_widget(Clear, popup);
        frame.render_widget(
            Paragraph::new(lines).wrap(Wrap { trim: false }).block(
                Block::bordered()
                    .title(lang.pick(" Help (F1/Esc to close) ", " ヘルプ（F1/Escで閉じる） ")),
            ),
            popup,
        );
    }
}

/// Returns a rectangle of the given percentage size centered in `area`.
pub fn centered(area: Rect, percent_x: u16, percent_y: u16) -> Rect {
    let [_, middle, _] = Layout::vertical([
        Constraint::Percentage((100 - percent_y) / 2),
        Constraint::Percentage(percent_y),
        Constraint::Percentage((100 - percent_y) / 2),
    ])
    .areas(area);
    let [_, center, _] = Layout::horizontal([
        Constraint::Percentage((100 - percent_x) / 2),
        Constraint::Percentage(percent_x),
        Constraint::Percentage((100 - percent_x) / 2),
    ])
    .areas(middle);
    center
}

/// Display width of one footer entry as drawn by `draw_footer`.
/// Lines each unselected menu entry gets (title, summary, design docs) so that every lab fits in `height` when possible.
pub fn menu_lines_per_item(count: usize, height: u16) -> usize {
    // the selected entry always takes three lines, so reserve two extra rows for it
    let rows = usize::from(height.saturating_sub(4));
    (1..=3).rev().find(|&n| n * count <= rows).unwrap_or(1)
}

/// Menu quick key for the lab at `index`: `1`–`9`, then `a`, `b`, `c`, ... (skipping the menu's own `j`, `k`, `q`).
pub fn menu_shortcut(index: usize) -> char {
    if index < 9 {
        return char::from(b'1' + index as u8);
    }
    ('a'..='z')
        .filter(|c| !matches!(c, 'j' | 'k' | 'q'))
        .nth(index - 9)
        .unwrap_or('?')
}

/// Inverse of [`menu_shortcut`].
pub fn index_of_menu_shortcut(c: char) -> Option<usize> {
    (0..32).find(|&i| menu_shortcut(i) == c)
}

fn footer_entry_width(key: &str, action: &str) -> usize {
    use unicode_width::UnicodeWidthStr;
    key.width() + action.width() + 5
}

/// Picks lab keys in priority order while they fit in `width`, then appends the pinned keys.
pub fn fit_footer_keys<'a>(
    keys: &[(&'a str, &'a str)],
    pinned: &[(&'a str, &'a str)],
    width: u16,
) -> Vec<(&'a str, &'a str)> {
    let mut budget = usize::from(width)
        .saturating_sub(pinned.iter().map(|(k, a)| footer_entry_width(k, a)).sum());
    let mut fitted = Vec::new();
    for &(key, action) in keys {
        let needed = footer_entry_width(key, action);
        if needed > budget {
            break;
        }
        budget -= needed;
        fitted.push((key, action));
    }
    fitted.extend_from_slice(pinned);
    fitted
}
