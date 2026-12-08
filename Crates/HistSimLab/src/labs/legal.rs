//! Placeholder for the Law and Agency lab; replaced by its implementation.

use crate::lab::{Lab, PlaceholderLab};

/// Creates the lab.
pub fn create(_seed: u64) -> Box<dyn Lab> {
    Box::new(PlaceholderLab::new(
        "legal",
        "Law and Agency",
        &["Docs/Design/LegalCode.md"],
    ))
}
