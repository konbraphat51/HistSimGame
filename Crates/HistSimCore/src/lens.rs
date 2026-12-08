//! Governance lenses: how each archetype presents information, names its agency currency and judges success.

use crate::regime::Archetype;
use crate::rng::hash_signed;

/// How a lens shows numbers to the player.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InfoMode {
    /// No numbers, only words (band).
    Qualitative,
    /// Rounded figures from census; unreliable when legibility is low (tributary).
    Legibility,
    /// Figures reported by vassals with small noise (feudal).
    Reported,
    /// Exact figures from price signals and statistics (liberal capitalism).
    Exact,
    /// Plan reports biased upward, shown with confidence bands (central planning).
    PlanReport,
}

/// A value as presented through a lens.
#[derive(Debug, Clone, PartialEq)]
pub enum Shown {
    /// The exact value.
    Exact(f64),
    /// An approximate value ("≈").
    Approx(f64),
    /// A reported value with a confidence band.
    Range { reported: f64, low: f64, high: f64 },
    /// A qualitative word.
    Word(&'static str),
}

/// Static description of a governance lens.
#[derive(Debug, Clone, Copy)]
pub struct Lens {
    /// Archetype that owns this lens.
    pub archetype: Archetype,
    /// Name of the agency currency spent on verbs.
    pub agency_name: &'static str,
    /// How numbers are shown.
    pub info_mode: InfoMode,
    /// The regime's own yardstick of success.
    pub success_metric: &'static str,
    /// How laws are changed under this regime.
    pub law_procedure: &'static str,
    /// One-line description of how play feels.
    pub feel: &'static str,
}

impl Lens {
    /// Returns the lens of an archetype.
    pub fn of(archetype: Archetype) -> Lens {
        match archetype {
            Archetype::Band => Lens {
                archetype,
                agency_name: "Consensus",
                info_mode: InfoMode::Qualitative,
                success_metric: "Survival and cohesion",
                law_procedure: "Custom drifts through elders' consensus",
                feel: "First among equals: propose, never command",
            },
            Archetype::Tributary => Lens {
                archetype,
                agency_name: "Mandate",
                info_mode: InfoMode::Legibility,
                success_metric: "Full granaries and dynastic continuity",
                law_procedure: "Imperial decree, bounded by tradition",
                feel: "Extract without exhausting; you see only what your census records",
            },
            Archetype::Feudal => Lens {
                archetype,
                agency_name: "Favor",
                info_mode: InfoMode::Reported,
                success_metric: "Loyal vassals and dynastic prestige",
                law_procedure: "Requires assent of the great vassals",
                feel: "All power is borrowed from your vassals",
            },
            Archetype::LiberalCapitalism => Lens {
                archetype,
                agency_name: "Political Capital",
                info_mode: InfoMode::Exact,
                success_metric: "Growth, approval and financial stability",
                law_procedure: "Parliamentary vote",
                feel: "Steer markets with indirect levers; you cannot order production",
            },
            Archetype::CentralPlanning => Lens {
                archetype,
                agency_name: "Plan Authority",
                info_mode: InfoMode::PlanReport,
                success_metric: "Plan fulfillment and industrial output",
                law_procedure: "Party congress",
                feel: "Command everything, but see through distorted reports",
            },
        }
    }

    /// Presents `value` through this lens; `legibility` is 0..1 and `key` makes noise stable per figure.
    pub fn present(&self, value: f64, typical: f64, legibility: f64, key: u64) -> Shown {
        let blur = (1.0 - legibility).clamp(0.0, 1.0);
        match self.info_mode {
            InfoMode::Exact => Shown::Exact(value),
            InfoMode::Reported => Shown::Approx(value * (1.0 + 0.1 * blur * hash_signed(key))),
            InfoMode::Legibility => {
                let noisy = value * (1.0 + 0.3 * blur * hash_signed(key));
                Shown::Approx(round_to_significant(noisy, 2))
            }
            InfoMode::PlanReport => {
                // Managers over-report output to secure easier targets (ratchet effect).
                let reported = value * (1.0 + 0.2 * blur + 0.05 * hash_signed(key));
                let band = reported * 0.25 * blur;
                Shown::Range {
                    reported,
                    low: reported - band,
                    high: reported + band,
                }
            }
            InfoMode::Qualitative => Shown::Word(qualitative_word(value / typical.max(1e-9))),
        }
    }
}

/// Maps a ratio to a typical value onto a qualitative word.
pub fn qualitative_word(ratio: f64) -> &'static str {
    match ratio {
        r if r < 0.5 => "Dire",
        r if r < 0.85 => "Scarce",
        r if r < 1.15 => "Enough",
        r if r < 2.0 => "Plenty",
        _ => "Abundant",
    }
}

fn round_to_significant(value: f64, digits: i32) -> f64 {
    if value == 0.0 {
        return 0.0;
    }
    let magnitude = value.abs().log10().floor() as i32;
    let factor = 10f64.powi(digits - 1 - magnitude);
    (value * factor).round() / factor
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plan_reports_are_biased_upward_when_illegible() {
        let lens = Lens::of(Archetype::CentralPlanning);
        match lens.present(100.0, 100.0, 0.0, 1) {
            Shown::Range {
                reported,
                low,
                high,
            } => {
                assert!(reported > 100.0);
                assert!(low < reported && reported < high);
            }
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn band_sees_words() {
        let lens = Lens::of(Archetype::Band);
        assert_eq!(lens.present(30.0, 100.0, 1.0, 0), Shown::Word("Dire"));
    }
}
