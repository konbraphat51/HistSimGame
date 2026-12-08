//! Placeholder for the War and Bargaining lab; replaced by its implementation.

use crate::lab::{Lab, PlaceholderLab};

/// Creates the lab.
pub fn create(_seed: u64) -> Box<dyn Lab> {
    Box::new(PlaceholderLab::new(
        "warfare",
        "War and Bargaining",
        &["Docs/Design/WarAndDiplomacy.md"],
    ))
}
