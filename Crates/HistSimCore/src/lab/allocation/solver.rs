//! The three allocation solvers behind one `Solver` trait (Strategy pattern); Economy.md §5.1-5.3.

use super::data::{GROUP_COUNT, GroupSpec, GroupVals, SolverKind, TIER_COUNT};

/// Environment shared by every solver call of one good in one tick.
#[derive(Clone, Debug)]
pub struct SolverContext {
    /// Effective community monitoring capacity `N_c`.
    pub community_capacity: f64,
    /// Quota rate `theta`: planned collection as a share of estimated need.
    pub quota_rate: f64,
    /// Standard deviation of the planner's relative knowledge error.
    pub knowledge_sigma: f64,
    /// Standard normal-ish draw per group scaling the knowledge error.
    pub noise: GroupVals,
    /// Capacity under-reporting (ratchet) per group, after audits.
    pub underreport: GroupVals,
    /// Output over-reporting per group, after audits.
    pub overreport: GroupVals,
    /// Plan priority tier per group.
    pub priority: [u8; GROUP_COUNT],
    /// Infrastructural power of the center (0..1); leakage is `leak_rate * (1 - infra)`.
    pub infra: f64,
}

/// One good flowing through one solver in one tick.
#[derive(Clone, Debug)]
pub struct ChannelInput<'a> {
    /// Group table.
    pub groups: &'a [GroupSpec; GROUP_COUNT],
    /// Output of each group routed into this channel.
    pub supply: GroupVals,
    /// What each group wants from this channel.
    pub wanted: GroupVals,
    /// Shared context.
    pub ctx: &'a SolverContext,
}

/// Result of one solver call.
#[derive(Clone, Debug, Default)]
pub struct ChannelOutcome {
    /// Quantity each group ends up holding from this channel.
    pub alloc: GroupVals,
    /// Wanted but not obtained (queue).
    pub unfilled: GroupVals,
    /// Quantity sold per producer (market only; own use otherwise).
    pub sold: GroupVals,
    /// Free-riding loss (reciprocity) or planner mismatch is computed by callers from `alloc`.
    pub lost: f64,
    /// Goods allocated beyond true need because of planner error.
    pub mismatch: f64,
    /// Quantity diverted from the plan by theft and corruption.
    pub leaked: f64,
    /// Planned collection target (redistribution).
    pub plan_target: f64,
    /// Quantity truly delivered to the center per group.
    pub delivered: GroupVals,
    /// Quantity the center believes it received (reported).
    pub reported: f64,
    /// Excess demand (market): demand minus supply.
    pub excess_demand: f64,
}

/// An allocation mode that turns supply and wants into holdings.
pub trait Solver {
    /// Which Polanyi mode this is.
    fn kind(&self) -> SolverKind;
    /// Allocates the channel's supply among the groups.
    fn solve(&self, input: &ChannelInput) -> ChannelOutcome;
}

/// Share ratio loss `tau_c = 1 - 1 / (1 + (N/N_c)^2)` of a community of size `size`.
pub fn free_rider_loss(size: f64, capacity: f64) -> f64 {
    1.0 - 1.0 / (1.0 + (size / capacity.max(1.0)).powi(2))
}

/// Sharing within kin communities; free-riding grows beyond the monitoring capacity.
pub struct ReciprocitySolver;

impl Solver for ReciprocitySolver {
    fn kind(&self) -> SolverKind {
        SolverKind::Reciprocity
    }

    fn solve(&self, input: &ChannelInput) -> ChannelOutcome {
        let mut out = ChannelOutcome {
            alloc: input.supply,
            ..Default::default()
        };
        let kin_count = input.groups.iter().map(|g| g.kin).max().unwrap_or(0) + 1;
        for kin in 0..kin_count {
            let members: Vec<usize> = (0..GROUP_COUNT)
                .filter(|&i| input.groups[i].kin == kin)
                .collect();
            pool_community(input, &members, &mut out);
        }
        for i in 0..GROUP_COUNT {
            out.sold[i] = input.supply[i];
            out.unfilled[i] = (input.wanted[i] - out.alloc[i]).max(0.0);
        }
        out
    }
}

/// Pools surplus and deficit inside one community (Economy.md §5.1).
fn pool_community(input: &ChannelInput, members: &[usize], out: &mut ChannelOutcome) {
    let size: f64 = members.iter().map(|&i| input.groups[i].pop).sum();
    let tau = free_rider_loss(size, input.ctx.community_capacity);
    let surplus_of = |i: usize| (input.supply[i] - input.wanted[i]).max(0.0);
    let deficit_of = |i: usize| (input.wanted[i] - input.supply[i]).max(0.0);
    let surplus: f64 = members.iter().map(|&i| surplus_of(i)).sum();
    let deficit: f64 = members.iter().map(|&i| deficit_of(i)).sum();
    if surplus <= 0.0 || deficit <= 0.0 {
        return;
    }
    let share_ratio = (surplus * (1.0 - tau) / deficit).min(1.0);
    let contributed = share_ratio * deficit / (1.0 - tau);
    for &i in members {
        out.alloc[i] =
            input.supply[i] + share_ratio * deficit_of(i) - contributed * surplus_of(i) / surplus;
    }
    out.lost += contributed - share_ratio * deficit;
}

/// Center collects a quota from reported capacity and distributes by priority tiers.
pub struct RedistributionSolver;

impl Solver for RedistributionSolver {
    fn kind(&self) -> SolverKind {
        SolverKind::Redistribution
    }

    fn solve(&self, input: &ChannelInput) -> ChannelOutcome {
        let ctx = input.ctx;
        let mut out = ChannelOutcome::default();
        let estimate =
            |i: usize| (input.wanted[i] * (1.0 + ctx.knowledge_sigma * ctx.noise[i])).max(0.0);
        let capacity: GroupVals =
            std::array::from_fn(|i| input.supply[i] * (1.0 - ctx.underreport[i]));
        let capacity_total: f64 = capacity.iter().sum();
        let estimated_need: f64 = (0..GROUP_COUNT).map(estimate).sum();
        out.plan_target = ctx.quota_rate * estimated_need;
        let collected = out.plan_target.min(capacity_total);
        for i in 0..GROUP_COUNT {
            let quota = if capacity_total > 0.0 {
                collected * capacity[i] / capacity_total
            } else {
                0.0
            };
            out.delivered[i] = quota.min(input.supply[i]);
            out.alloc[i] = input.supply[i] - out.delivered[i];
            out.reported += out.delivered[i] * (1.0 + ctx.overreport[i]);
        }
        let stock: f64 = out.delivered.iter().sum();
        out.leaked = stock * LEAK_RATE * (1.0 - ctx.infra);
        self.divert(input, &mut out);
        let physical = stock - out.leaked;
        let wants: GroupVals = std::array::from_fn(estimate);
        let planned = fill_by_tiers(&wants, &ctx.priority, out.reported);
        let actual = ration_planned(&planned, &ctx.priority, physical);
        for i in 0..GROUP_COUNT {
            out.alloc[i] += actual[i];
            out.sold[i] = out.delivered[i];
            out.unfilled[i] = (input.wanted[i] - out.alloc[i]).max(0.0);
            out.mismatch += (actual[i] - input.wanted[i]).max(0.0);
        }
        out
    }
}

impl RedistributionSolver {
    /// Gives leaked goods to well-connected groups in proportion to connection times size.
    fn divert(&self, input: &ChannelInput, out: &mut ChannelOutcome) {
        let weights: GroupVals =
            std::array::from_fn(|i| input.groups[i].connection * input.groups[i].pop);
        let total: f64 = weights.iter().sum();
        if total <= 0.0 {
            return;
        }
        for i in 0..GROUP_COUNT {
            out.alloc[i] += out.leaked * weights[i] / total;
        }
    }
}

/// Share of the collected stock that leaks when infrastructural power is zero.
const LEAK_RATE: f64 = 0.30;

/// Fills `wants` tier by tier from `stock`; lower tiers are served first.
fn fill_by_tiers(wants: &GroupVals, priority: &[u8; GROUP_COUNT], stock: f64) -> GroupVals {
    let mut result = [0.0; GROUP_COUNT];
    let mut remaining = stock.max(0.0);
    for tier in 0..TIER_COUNT {
        let tier_want: f64 = (0..GROUP_COUNT)
            .filter(|&i| priority[i] == tier)
            .map(|i| wants[i])
            .sum();
        if tier_want <= 0.0 {
            continue;
        }
        let give = remaining.min(tier_want);
        for i in (0..GROUP_COUNT).filter(|&i| priority[i] == tier) {
            result[i] = give * wants[i] / tier_want;
        }
        remaining -= give;
    }
    result
}

/// Hands out the planned amounts from the physically available stock, tier by tier.
fn ration_planned(planned: &GroupVals, priority: &[u8; GROUP_COUNT], physical: f64) -> GroupVals {
    fill_by_tiers(planned, priority, physical)
}

/// Prices clear the market by rationing proportionally when demand exceeds supply.
pub struct MarketSolver;

impl Solver for MarketSolver {
    fn kind(&self) -> SolverKind {
        SolverKind::Market
    }

    fn solve(&self, input: &ChannelInput) -> ChannelOutcome {
        let supply: f64 = input.supply.iter().sum();
        let demand: f64 = input.wanted.iter().sum();
        let mut out = ChannelOutcome {
            excess_demand: demand - supply,
            ..Default::default()
        };
        let buy_ratio = if demand > supply && demand > 0.0 {
            supply / demand
        } else {
            1.0
        };
        let sell_ratio = if supply > demand && supply > 0.0 {
            demand / supply
        } else {
            1.0
        };
        for i in 0..GROUP_COUNT {
            out.alloc[i] = input.wanted[i] * buy_ratio;
            out.unfilled[i] = input.wanted[i] - out.alloc[i];
            out.sold[i] = input.supply[i] * sell_ratio;
        }
        out
    }
}

/// Returns the solver implementing `kind`.
pub fn solver_for(kind: SolverKind) -> Box<dyn Solver> {
    match kind {
        SolverKind::Reciprocity => Box::new(ReciprocitySolver),
        SolverKind::Redistribution => Box::new(RedistributionSolver),
        SolverKind::Market => Box::new(MarketSolver),
    }
}
