//! Placeholder for the Geography and Divergence lab; replaced by its implementation.

use crate::lab::{Lab, PlaceholderLab};

/// Creates the lab.
pub fn create(_seed: u64) -> Box<dyn Lab> {
    Box::new(PlaceholderLab::new(
        "divergence",
        "Geography and Divergence",
        &["Docs/Design/GeographyAndDivergence.md"],
    ))
}
