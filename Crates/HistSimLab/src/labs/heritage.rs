//! Placeholder for the Language and Heritage lab; replaced by its implementation.

use crate::lab::{Lab, PlaceholderLab};

/// Creates the lab.
pub fn create(_seed: u64) -> Box<dyn Lab> {
    Box::new(PlaceholderLab::new(
        "heritage",
        "Language and Heritage",
        &["Docs/Design/LanguageAndHeritage.md"],
    ))
}
