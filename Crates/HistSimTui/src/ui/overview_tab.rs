//! Overview tab: the player's lens, own economy statistics and regime mix, all seen through the lens.

use histsim_core::goods::Good;
use histsim_core::regime::{MARKET, RECIPROCITY, REDISTRIBUTION};
use histsim_core::world::World;
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Paragraph, Wrap};

use super::format::{LensView, Precision, format_shown, shown_ratio, text_bar};

const BAR_WIDTH: usize = 14;

/// Draws the overview of the player's polity.
pub fn draw(frame: &mut Frame, area: Rect, world: &World) {
    let id = world.player;
    let polity = &world.polities[id];
    let lens = polity.lens();
    let view = LensView::of_player(world);
    let needs = world.needs(id);
    let label = Style::new().fg(Color::Cyan);
    let mut lines = vec![
        Line::from(vec![
            Span::styled("Success: ", label),
            Span::raw(lens.success_metric),
        ]),
        Line::from(vec![Span::styled("Feel: ", label), Span::raw(lens.feel)]),
        Line::from(vec![
            Span::styled("Laws: ", label),
            Span::raw(lens.law_procedure),
        ]),
        Line::from(format!(
            "Population {} M   Tech {}   Legibility {}",
            view.text(
                world.population(id),
                // Typical size is what the land fed at the start (carrying capacity).
                world
                    .regions
                    .iter()
                    .filter(|r| r.owner == id)
                    .map(|r| r.carrying_population)
                    .sum(),
                id,
                30,
                Precision::Whole
            ),
            view.text(polity.tech, 2.0, id, 31, Precision::Tenths),
            view.text(polity.info_capacity, 0.6, id, 32, Precision::Percent),
        )),
        Line::from(format!(
            "Legitimacy {}   Trade: {}",
            // Legitimacy falls as de facto practice drifts from the de jure laws.
            view.text(
                (1.0 - 3.0 * polity.tension()).max(0.0),
                1.0,
                id,
                33,
                Precision::Percent
            ),
            polity.laws.trade_policy.name(),
        )),
        Line::raw(""),
        Line::styled(
            format!(
                "{:<12}{:>14}{:>14}{:>17}",
                "Good", "Stock", "Output", "Satisfied"
            ),
            Style::new().add_modifier(Modifier::BOLD),
        ),
    ];
    for good in Good::ALL {
        let g = good.index();
        lines.push(Line::from(format!(
            "{:<12}{:>14}{:>14}{:>17}",
            good.name(),
            view.text(polity.stocks[g], needs[g], id, g as u64, Precision::Whole),
            view.text(
                polity.production[g],
                needs[g],
                id,
                10 + g as u64,
                Precision::Whole
            ),
            view.text(
                polity.satisfaction[g],
                1.0,
                id,
                20 + g as u64,
                Precision::Percent
            ),
        )));
    }
    lines.push(Line::styled(
        "Regime mix",
        Style::new().add_modifier(Modifier::BOLD),
    ));
    let mix = [
        ("Reciprocity", RECIPROCITY),
        ("Redistribution", REDISTRIBUTION),
        ("Market", MARKET),
    ];
    for (name, component) in mix {
        let shown = view.show(
            polity.regime.vector.alloc[component],
            1.0 / 3.0,
            id,
            40 + component as u64,
        );
        lines.push(Line::from(vec![
            Span::raw(format!("{name:<15}")),
            Span::styled(
                text_bar(shown_ratio(&shown, 1.0), BAR_WIDTH),
                Style::new().fg(Color::Green),
            ),
            Span::raw(format!(" {}", format_shown(&shown, Precision::Percent))),
        ]));
    }
    frame.render_widget(
        Paragraph::new(lines)
            .wrap(Wrap { trim: true })
            .block(Block::bordered().title("Overview (as your regime sees it)")),
        area,
    );
}
