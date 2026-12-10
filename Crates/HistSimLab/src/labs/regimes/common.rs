//! Drawing helpers shared by the four scenario screens: text fitting, header, cause log and summary box.

use histsim_core::lab::regimes::{EventLog, LogLine};
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph};

use crate::i18n::Lang;

/// Dimmed style for labels and secondary text.
pub const DIM: Style = Style::new().fg(Color::DarkGray);

/// Display width of a text in terminal cells.
pub fn text_width(text: &str) -> usize {
    Span::raw(text).width()
}

/// Cuts `text` to at most `width` display cells.
pub fn fit(text: &str, width: usize) -> String {
    let mut out = String::new();
    let mut used = 0;
    for c in text.chars() {
        let w = Span::raw(c.to_string()).width();
        if used + w > width {
            break;
        }
        out.push(c);
        used += w;
    }
    out
}

/// Cuts and right-pads `text` to exactly `width` display cells.
pub fn pad(text: &str, width: usize) -> String {
    let cut = fit(text, width);
    let blank = width.saturating_sub(text_width(&cut));
    cut + &" ".repeat(blank)
}

/// Centers `text` in `width` display cells.
pub fn center(text: &str, width: usize) -> String {
    let cut = fit(text, width);
    let blank = width.saturating_sub(text_width(&cut));
    format!(
        "{}{}{}",
        " ".repeat(blank / 2),
        cut,
        " ".repeat(blank - blank / 2)
    )
}

/// Splits `text` into lines of at most `width` display cells, breaking at spaces when possible; continuation lines are indented by two cells.
pub fn wrap(text: &str, width: usize) -> Vec<String> {
    let width = width.max(8);
    let mut lines = Vec::new();
    let mut current = String::new();
    let mut used = 0;
    for c in text.chars() {
        let w = Span::raw(c.to_string()).width();
        if used + w > width {
            let carry = match current.rfind(' ').filter(|&at| at > 2) {
                Some(at) if c != ' ' => current.split_off(at + 1),
                _ => String::new(),
            };
            lines.push(current.trim_end().to_string());
            current = format!("  {carry}");
            used = text_width(&current);
        }
        current.push(c);
        used += w;
    }
    lines.push(current);
    lines
}

/// Static description of a scenario: who the player is, the dilemma, and the binding stock.
pub struct Premise {
    /// "You are ..." in English and Japanese.
    pub you: (&'static str, &'static str),
    /// The dilemma in English and Japanese.
    pub dilemma: (&'static str, &'static str),
    /// The binding stock in English and Japanese.
    pub binding: (&'static str, &'static str),
}

/// Number of rows the header takes at `width`.
pub fn header_height(premise: &Premise, width: u16, lang: Lang) -> u16 {
    header_lines(premise, width, lang).len().min(6) as u16
}

fn header_lines(premise: &Premise, width: u16, lang: Lang) -> Vec<Line<'static>> {
    let rows = [
        (
            lang.pick("You are", "あなたは"),
            Color::Cyan,
            lang.pick(premise.you.0, premise.you.1),
        ),
        (
            lang.pick("Dilemma", "ジレンマ"),
            Color::Yellow,
            lang.pick(premise.dilemma.0, premise.dilemma.1),
        ),
        (
            lang.pick("Binding stock", "拘束ストック"),
            Color::Magenta,
            lang.pick(premise.binding.0, premise.binding.1),
        ),
    ];
    let mut out = Vec::new();
    for (label, color, text) in rows {
        let label_width = text_width(label) + 2;
        let body = wrap(text, (width as usize).saturating_sub(label_width).max(8));
        for (i, part) in body.into_iter().enumerate() {
            let head = if i == 0 {
                Span::styled(
                    format!("{label}: "),
                    Style::new().fg(color).add_modifier(Modifier::BOLD),
                )
            } else {
                Span::raw(" ".repeat(label_width))
            };
            out.push(Line::from(vec![
                head,
                Span::raw(part.trim_start_matches("  ").to_string()),
            ]));
        }
    }
    out
}

/// Draws the premise header.
pub fn draw_header(frame: &mut Frame, area: Rect, premise: &Premise, lang: Lang) {
    frame.render_widget(
        Paragraph::new(header_lines(premise, area.width, lang)),
        area,
    );
}

/// Draws the cause log (newest at the bottom), or the summary when the scenario is over.
pub fn draw_log(
    frame: &mut Frame,
    area: Rect,
    log: &EventLog,
    summary: Option<Vec<LogLine>>,
    notice: Option<&str>,
    lang: Lang,
) {
    let title = match (&summary, lang) {
        (Some(_), Lang::En) => " Summary (n: play again, 1-4: other regimes) ",
        (Some(_), Lang::Ja) => " 総括 (n: もう一度、1-4: 他の体制) ",
        (None, Lang::En) => " Why it happened ",
        (None, Lang::Ja) => " 原因ログ ",
    };
    let notice = notice.filter(|_| summary.is_none());
    let block = Block::default()
        .borders(Borders::TOP)
        .title(title)
        .border_style(DIM);
    let inner = block.inner(area);
    frame.render_widget(block, area);
    let width = inner.width as usize;
    let mut lines: Vec<Line> = Vec::new();
    let source: Vec<&LogLine> = match &summary {
        Some(lines) => lines.iter().collect(),
        None => log.lines().iter().collect(),
    };
    let skip = if summary.is_some() {
        0
    } else {
        source.len().saturating_sub(inner.height as usize * 2)
    };
    for entry in &source[skip..] {
        let text = match lang {
            Lang::En => &entry.en,
            Lang::Ja => &entry.ja,
        };
        let color = if summary.is_some() {
            Color::Green
        } else {
            Color::Reset
        };
        for part in wrap(text, width) {
            lines.push(Line::styled(part, Style::new().fg(color)));
        }
    }
    let mut height = inner.height as usize;
    if let Some(notice) = notice {
        height = height.saturating_sub(1);
        let keep = lines.len().saturating_sub(height);
        lines.drain(..keep);
        lines.push(Line::styled(
            format!("! {notice}"),
            Style::new().fg(Color::Red).add_modifier(Modifier::BOLD),
        ));
    } else {
        let keep = lines.len().saturating_sub(height);
        lines.drain(..keep);
    }
    frame.render_widget(Paragraph::new(lines), inner);
}

/// Colour that goes from red (low) to green (high).
pub fn heat(value: f64) -> Color {
    if value < 0.35 {
        Color::Red
    } else if value < 0.6 {
        Color::Yellow
    } else {
        Color::Green
    }
}
