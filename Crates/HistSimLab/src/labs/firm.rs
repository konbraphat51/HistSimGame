//! Placeholder for the Firm under Host Regimes lab; replaced by its implementation.

use crate::lab::{Lab, PlaceholderLab};

/// Creates the lab.
pub fn create(_seed: u64) -> Box<dyn Lab> {
    Box::new(PlaceholderLab::new(
        "firm",
        "Firm under Host Regimes",
        &["Docs/Design/PlayableFirms.md"],
    ))
}
