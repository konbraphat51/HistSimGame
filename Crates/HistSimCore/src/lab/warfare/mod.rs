//! War and Bargaining lab model: cohesion-based battles, a supply/command-delay campaign line and Fearon-style bargaining.
//!
//! Prototypes `Docs/Design/WarAndDiplomacy.md` §3 (logistics), §4 (command delay), §5.3 (resolver), §10.1 (war aims) and §11.5 (bargaining model of war).

pub mod bargaining;
pub mod battle;
pub mod campaign;

/// Draws a standard normal sample (Box-Muller) from a deterministic generator.
pub(crate) fn sample_normal(rng: &mut crate::rng::RngSplitMix) -> f64 {
    let u1 = rng.next_f64().max(1e-12);
    let u2 = rng.next_f64();
    (-2.0 * u1.ln()).sqrt() * (std::f64::consts::TAU * u2).cos()
}
