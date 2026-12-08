//! Formatting of lens-filtered values and shared styling helpers.

use histsim_core::lens::{Lens, Shown};
use histsim_core::world::{Polity, PolityId, World};
use ratatui::style::Color;

/// How many decimals (or which unit) a figure is shown with when the lens allows numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Precision {
    /// Integer.
    Whole,
    /// One decimal.
    Tenths,
    /// Ratio shown as a percentage.
    Percent,
}

/// Formats a presented value: `Approx` as "≈12", `Range` as "≈12 (9–15)", words verbatim.
pub fn format_shown(shown: &Shown, precision: Precision) -> String {
    match shown {
        Shown::Exact(v) => number(*v, precision),
        Shown::Approx(v) => format!("≈{}", number(*v, precision)),
        Shown::Range {
            reported,
            low,
            high,
        } => {
            let unit = if precision == Precision::Percent {
                "%"
            } else {
                ""
            };
            format!(
                "≈{} ({}–{}{unit})",
                number(*reported, precision),
                plain(low.max(0.0), precision),
                plain(*high, precision),
            )
        }
        Shown::Word(word) => (*word).to_string(),
    }
}

/// A number without its percent sign (used inside ranges, where the unit trails the band).
fn plain(value: f64, precision: Precision) -> String {
    number(value, precision).trim_end_matches('%').to_string()
}

fn number(value: f64, precision: Precision) -> String {
    match precision {
        Precision::Whole => format!("{value:.0}"),
        Precision::Tenths => format!("{value:.1}"),
        Precision::Percent => format!("{:.0}%", value * 100.0),
    }
}

/// Fill ratio (0..=1) for a bar: numbers are divided by `full`, words map to fixed levels.
pub fn shown_ratio(shown: &Shown, full: f64) -> f64 {
    let ratio = match shown {
        Shown::Exact(v) | Shown::Approx(v) => v / full,
        Shown::Range { reported, .. } => reported / full,
        Shown::Word("Dire") => 0.1,
        Shown::Word("Scarce") => 0.3,
        Shown::Word("Enough") => 0.5,
        Shown::Word("Plenty") => 0.7,
        Shown::Word(_) => 0.9,
    };
    ratio.clamp(0.0, 1.0)
}

/// Renders a ratio as a text bar of `width` cells.
pub fn text_bar(ratio: f64, width: usize) -> String {
    let filled = (ratio.clamp(0.0, 1.0) * width as f64).round() as usize;
    format!("{}{}", "█".repeat(filled), "░".repeat(width - filled))
}

/// The player's way of seeing numbers: its lens and information capacity.
#[derive(Debug, Clone, Copy)]
pub struct LensView {
    lens: Lens,
    legibility: f64,
}

impl LensView {
    /// Creates the view of the world's player.
    pub fn of_player(world: &World) -> Self {
        let player = &world.polities[world.player];
        Self {
            lens: player.lens(),
            legibility: player.info_capacity,
        }
    }

    /// Presents a figure about `subject`; `slot` distinguishes figures so their noise stays stable.
    pub fn show(&self, value: f64, typical: f64, subject: PolityId, slot: u64) -> Shown {
        let key = ((subject as u64) << 16) | slot;
        self.lens.present(value, typical, self.legibility, key)
    }

    /// Presents and formats in one step.
    pub fn text(
        &self,
        value: f64,
        typical: f64,
        subject: PolityId,
        slot: u64,
        precision: Precision,
    ) -> String {
        format_shown(&self.show(value, typical, subject, slot), precision)
    }
}

/// Map and table color of a polity.
pub fn polity_color(polity: &Polity) -> Color {
    let (r, g, b) = polity.color;
    Color::Rgb(r, g, b)
}

/// Formats a date as "1840-Jan".
pub fn format_date(year: i32, month: u32) -> String {
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    format!("{year}-{}", MONTHS[(month as usize).saturating_sub(1) % 12])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_each_shown_kind() {
        assert_eq!(format_shown(&Shown::Exact(12.0), Precision::Whole), "12");
        assert_eq!(format_shown(&Shown::Approx(12.4), Precision::Whole), "≈12");
        assert_eq!(
            format_shown(
                &Shown::Range {
                    reported: 12.0,
                    low: 9.0,
                    high: 15.0
                },
                Precision::Whole
            ),
            "≈12 (9–15)"
        );
        assert_eq!(
            format_shown(&Shown::Word("Scarce"), Precision::Whole),
            "Scarce"
        );
        assert_eq!(format_shown(&Shown::Exact(0.97), Precision::Percent), "97%");
        let band = Shown::Range {
            reported: 1.04,
            low: 0.93,
            high: 1.14,
        };
        assert_eq!(format_shown(&band, Precision::Percent), "≈104% (93–114%)");
    }
}
