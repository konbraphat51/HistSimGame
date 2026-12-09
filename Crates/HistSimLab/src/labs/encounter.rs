//! Placeholder for the System Encounter lab; replaced by its implementation.

use crate::lab::{Lab, PlaceholderLab};

/// Creates the lab.
pub fn create(_seed: u64) -> Box<dyn Lab> {
    Box::new(PlaceholderLab::new(
        "encounter",
        "System Encounter",
        &[
            "Docs/Design/StagesAndSystems.md",
            "Docs/Design/InterRegimeExchange.md",
        ],
    ))
}
