//! Placeholder for the Four New Regimes lab; replaced by its implementation.

use crate::lab::{Lab, PlaceholderLab};

/// Creates the lab.
pub fn create(_seed: u64) -> Box<dyn Lab> {
    Box::new(PlaceholderLab::new(
        "regimes",
        "Four New Regimes",
        &["Docs/Design/StagesAndSystems.md"],
    ))
}
