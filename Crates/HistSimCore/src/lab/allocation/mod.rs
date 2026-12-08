//! Allocation lab model: one small economy solved by reciprocity, redistribution and market in a blend (Economy.md §5).
//!
//! The model is UI-agnostic: `Economy::step` advances one tick and fills a `Report` with outcomes and cause breakdowns.

#![allow(clippy::needless_range_loop)]

mod data;
mod economy;
mod report;
mod solver;

pub use data::{
    GOOD_COUNT, GROUP_COUNT, Good, GoodSpec, GroupSpec, GroupVals, Role, SOLVER_COUNT, SolverKind,
    TIER_COUNT, default_goods, default_groups,
};
pub use economy::{Economy, GoodState};
pub use report::{EventKind, GoodReport, GroupReport, LogEvent, Losses, PriceRegime, Report};
pub use solver::{
    ChannelInput, ChannelOutcome, MarketSolver, ReciprocitySolver, RedistributionSolver, Solver,
    SolverContext, free_rider_loss, solver_for,
};

#[cfg(test)]
mod tests;
