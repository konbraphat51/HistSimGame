//! "Why here?": decomposes a region's milestone (or lead) into hazard contributions of the current run.

use super::montecarlo::Metric;
use super::sim::{Milestone, Origin, ShockTally, Sim};

/// Whether the region got the milestone, and when and how.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum WhyStatus {
    /// Reached at `step`.
    Reached {
        /// Step at whose end it was reached.
        step: u32,
        /// How it was reached.
        origin: Origin,
        /// Whether this region was the first in the world.
        first: bool,
    },
    /// Not reached yet.
    Pending,
}

/// One line of the explanation; the UI localizes and formats it.
#[derive(Debug, Clone, PartialEq)]
pub enum WhyLine {
    /// Average candidate-species (or ore, appropriability) factor while waiting.
    Species(f64),
    /// Average population-scale factor.
    Population(f64),
    /// Average connectivity (N_eff / N) factor.
    Connectivity(f64),
    /// Average environment factor (population pressure, water, organization).
    Environment(f64),
    /// Cumulative local hazard (invention); with its share of the total.
    LocalHazard {
        /// Summed hazard.
        total: f64,
        /// Share of local hazard in local plus inflow, 0..1.
        share: f64,
    },
    /// Cumulative diffusion inflow hazard.
    InflowHazard {
        /// Summed hazard.
        total: f64,
        /// Share of inflow in local plus inflow, 0..1.
        share: f64,
    },
    /// The neighbour that contributed most inflow.
    TopSource {
        /// Source region.
        region: usize,
        /// Fraction of total inflow, 0..1.
        share: f64,
    },
    /// Shocks suffered before reaching the milestone (or so far).
    Shocks(ShockTally),
    /// Steps spent waiting without the milestone.
    StepsWaited(u32),
    /// Current population.
    Pop(f64),
    /// Current farming level.
    Agri(f64),
    /// Current organization level.
    Org(f64),
    /// Current technology stock.
    Tech(f64),
    /// Current complexity.
    Complexity(f64),
    /// Steps spent leading.
    LeadSteps(u32),
}

/// Explanation of one region for one metric.
#[derive(Debug, Clone)]
pub struct WhyReport {
    /// Explained region.
    pub region: usize,
    /// Explained metric.
    pub metric: Metric,
    /// Reached or pending.
    pub status: WhyStatus,
    /// Cause lines.
    pub lines: Vec<WhyLine>,
}

/// Builds the explanation of `region` for `metric` from the run so far.
pub fn explain(sim: &Sim, region: usize, metric: Metric) -> WhyReport {
    match metric {
        Metric::First(milestone) => explain_milestone(sim, region, milestone),
        Metric::LeaderAtEnd | Metric::LeaderMostSteps => explain_lead(sim, region, metric),
    }
}

fn explain_milestone(sim: &Sim, region: usize, milestone: Milestone) -> WhyReport {
    let reach = sim.reach(region, milestone);
    let status = match reach {
        Some(r) => WhyStatus::Reached {
            step: r.step,
            origin: r.origin,
            first: sim.first_mover(milestone) == Some(region),
        },
        None => WhyStatus::Pending,
    };
    let state = sim.state(region);
    let mut lines = Vec::new();
    if matches!(milestone, Milestone::Cities) {
        lines.push(WhyLine::Pop(state.pop));
        lines.push(WhyLine::Agri(state.agri));
    } else {
        push_ledger_lines(sim, region, milestone, &mut lines);
    }
    let shocks = reach.map_or_else(|| sim.shocks(region), |r| r.shocks);
    lines.push(WhyLine::Shocks(shocks));
    WhyReport {
        region,
        metric: Metric::First(milestone),
        status,
        lines,
    }
}

fn push_ledger_lines(sim: &Sim, region: usize, milestone: Milestone, lines: &mut Vec<WhyLine>) {
    let ledger = sim.ledger(region, milestone);
    let steps = f64::from(ledger.steps.max(1));
    lines.push(WhyLine::Species(ledger.species / steps));
    lines.push(WhyLine::Population(ledger.population / steps));
    lines.push(WhyLine::Connectivity(ledger.connectivity / steps));
    lines.push(WhyLine::Environment(ledger.environment / steps));
    let total = ledger.local + ledger.inflow;
    let share = |part: f64| if total > 0.0 { part / total } else { 0.0 };
    lines.push(WhyLine::LocalHazard {
        total: ledger.local,
        share: share(ledger.local),
    });
    lines.push(WhyLine::InflowHazard {
        total: ledger.inflow,
        share: share(ledger.inflow),
    });
    let top = ledger
        .sources
        .iter()
        .enumerate()
        .filter(|&(_, &amount)| amount > 0.0)
        .max_by(|a, b| a.1.partial_cmp(b.1).unwrap_or(std::cmp::Ordering::Equal));
    if let Some((source, &amount)) = top {
        lines.push(WhyLine::TopSource {
            region: source,
            share: amount / ledger.inflow.max(1e-12),
        });
    }
    lines.push(WhyLine::StepsWaited(ledger.steps));
}

fn explain_lead(sim: &Sim, region: usize, metric: Metric) -> WhyReport {
    let state = sim.state(region);
    let lines = vec![
        WhyLine::Pop(state.pop),
        WhyLine::Agri(state.agri),
        WhyLine::Org(state.org),
        WhyLine::Tech(state.tech),
        WhyLine::Complexity(state.complexity()),
        WhyLine::LeadSteps(sim.lead_steps()[region]),
        WhyLine::Shocks(sim.shocks(region)),
    ];
    let status = if sim.outcome(metric) == Some(region) {
        WhyStatus::Reached {
            step: sim.step_index(),
            origin: Origin::Threshold,
            first: true,
        }
    } else {
        WhyStatus::Pending
    };
    WhyReport {
        region,
        metric,
        status,
        lines,
    }
}
