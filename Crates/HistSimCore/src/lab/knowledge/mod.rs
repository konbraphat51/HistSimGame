//! Technology lab model: a knowledge graph whose nodes are discovered, diffused and lost per polity.
//!
//! Prototypes `Docs/Design/Technology.md` (hazard §5, diffusion §6, loss §7, research styles §8) in reduced form.

mod catalog;
mod world;

pub use catalog::{
    BRONZE, CULTIVATION, Component, FIRE, Field, IRRIGATION, NODES, NUMERALS, NodeDef, PLOUGH,
    PRINTING, Resource, STYLES, Style, StyleProfile, WRITING,
};
pub use world::{
    Channel, Event, EventKind, HazardBreakdown, KNOWN, KnowledgeWorld, NODE_COUNT, NodeState,
    Origin, Polity, PracticeBreakdown, START_YEAR, STEP_YEARS,
};
