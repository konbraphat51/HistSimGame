//! Placeholder for the Firm as Gateway lab; replaced by its implementation.

use crate::lab::{Lab, PlaceholderLab};

/// Creates the lab.
pub fn create(_seed: u64) -> Box<dyn Lab> {
    Box::new(PlaceholderLab::new(
        "gateway",
        "Firm as Gateway",
        &[
            "Docs/Design/PlayableFirms.md",
            "Docs/Design/StagesAndSystems.md",
        ],
    ))
}
