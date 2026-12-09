//! Experience prototypes ("labs"): small, self-contained models of single design documents, playable through `histsim_lab`.
//!
//! Each module implements the model of one design document in reduced form; none of them is wired into `world::World` yet.

pub mod allocation;
pub mod colony;
pub mod culture;
pub mod divergence;
pub mod encounter;
pub mod firm;
pub mod gateway;
pub mod heritage;
pub mod knowledge;
pub mod legal;
pub mod regimes;
pub mod warfare;
