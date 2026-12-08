//! Placeholder for the Economy lab; replaced by its implementation.

use crate::lab::{Lab, PlaceholderLab};

/// Creates the lab.
pub fn create(_seed: u64) -> Box<dyn Lab> {
    Box::new(PlaceholderLab::new(
        "allocation",
        "Economy",
        &["Docs/Design/Economy.md"],
    ))
}
