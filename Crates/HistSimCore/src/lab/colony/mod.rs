//! Colony lab model: light-lag governance with charters, delayed orders, stale news, autonomy drift and interstellar trade pricing.
//!
//! Prototypes `Docs/Design/SpaceAndXenology.md` §6 and §16 in reduced form; one tick is one common-frame year.

pub mod charter;
pub mod physics;
pub mod state;
pub mod types;
pub mod world;

pub use charter::{
    AmendmentRule, Charter, ClauseRow, EmergencyPowers, ExitClause, GovernorSelection,
    LegislativeAutonomy, RigidityBreakdown, TradeProtocol,
};
pub use state::{Colony, DriftBreakdown};
pub use types::{
    Change, ChangeKind, EventKind, EventRecord, KnownState, News, NewsKind, Order, OrderKind,
    OrderOutcome, Premise, Resolution, SITES, Site, Status,
};
pub use world::{ColonyWorld, FoundError, OrderError, START_YEAR};
