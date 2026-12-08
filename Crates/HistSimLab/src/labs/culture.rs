//! Placeholder for the Culture and Religion lab; replaced by its implementation.

use crate::lab::{Lab, PlaceholderLab};

/// Creates the lab.
pub fn create(_seed: u64) -> Box<dyn Lab> {
    Box::new(PlaceholderLab::new(
        "culture",
        "Culture and Religion",
        &["Docs/Design/CultureAndReligion.md"],
    ))
}
