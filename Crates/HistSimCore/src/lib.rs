//! Simulation core of HistSimGame: regimes, governance lenses, economy and inter-regime exchange protocols.
//!
//! The crate is UI-agnostic; frontends read [`world::World`] and submit [`verb::Verb`]s and [`exchange::ChannelProposal`]s.

pub mod ai;
pub mod exchange;
pub mod goods;
pub mod lab;
pub mod lens;
pub mod regime;
pub mod rng;
pub mod scenario;
pub mod verb;
pub mod world;
