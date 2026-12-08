//! Registry of all labs, in menu order.

pub mod allocation;
pub mod colony;
pub mod culture;
pub mod divergence;
pub mod heritage;
pub mod knowledge;
pub mod legal;
pub mod warfare;

use crate::lab::Lab;

/// Creates every lab with the given seed, in menu order.
pub fn all(seed: u64) -> Vec<Box<dyn Lab>> {
    vec![
        heritage::create(seed),
        divergence::create(seed),
        knowledge::create(seed),
        culture::create(seed),
        allocation::create(seed),
        legal::create(seed),
        warfare::create(seed),
        colony::create(seed),
    ]
}
