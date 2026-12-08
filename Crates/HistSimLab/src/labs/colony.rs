//! Placeholder for the Space Colony lab; replaced by its implementation.

use crate::lab::{Lab, PlaceholderLab};

/// Creates the lab.
pub fn create(_seed: u64) -> Box<dyn Lab> {
    Box::new(PlaceholderLab::new(
        "colony",
        "Space Colony",
        &["Docs/Design/SpaceAndXenology.md"],
    ))
}
