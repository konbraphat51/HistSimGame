//! The lab economy: production, blended solving, dual-track wedges, settlement and the player's actions.

use crate::rng::RngSplitMix;

use super::data::{
    GOOD_COUNT, GROUP_COUNT, Good, GoodSpec, GroupSpec, GroupVals, SOLVER_COUNT, SolverKind,
    TIER_COUNT, default_goods, default_groups,
};
use super::report::{EventKind, GoodReport, GroupReport, LogEvent, Losses, PriceRegime, Report};
use super::solver::{
    ChannelInput, ChannelOutcome, MarketSolver, ReciprocitySolver, RedistributionSolver, Solver,
    SolverContext, free_rider_loss,
};

/// Per-good, per-group quantities.
type GoodGroup = [[f64; GROUP_COUNT]; GOOD_COUNT];

/// Base monitoring capacity `N_c` of a kin community without audits.
const BASE_COMMUNITY: f64 = 250.0;
/// Information-processing capacity of the center (goods it can plan well).
const INFO_CAPACITY: f64 = 4.0;
/// Planner error scale `sigma_0`.
const SIGMA0: f64 = 0.12;
/// Share of attention consumed per audit level.
const ATTENTION_PER_LEVEL: f64 = 0.12;
/// Highest monitoring level.
const MAX_MONITORING: u8 = 4;
/// Price adjustment steps per tick.
const PRICE_ITERATIONS: usize = 4;
/// Price adjustment speed `kappa`.
const PRICE_SPEED: f64 = 0.35;
/// Price bounds relative to the reference price.
const PRICE_BOUNDS: (f64, f64) = (0.25, 6.0);
/// Supply elasticity with respect to the effective producer price.
const SUPPLY_ELASTICITY: f64 = 0.3;
/// Share of market revenue paid as rents and salaries (scaled by `1 - reciprocity`).
const RENT_LEVY: f64 = 0.09;
/// Share of market revenue paid as returns on wealth (scaled by the market weight).
const CAPITAL_LEVY: f64 = 0.04;
/// Share of wealth spent per tick.
const WEALTH_SPENDING: f64 = 0.08;
/// Per-tick strength of the price level anchor (0 none, 1 full).
const PRICE_ANCHOR: f64 = 0.3;
/// Event log capacity.
const LOG_CAPACITY: usize = 200;

/// Player-visible state of one good's sector.
#[derive(Clone, Debug)]
pub struct GoodState {
    /// How plan and market price relate.
    pub regime: PriceRegime,
    /// Administered price (tracks the market price in `Unified`).
    pub plan_price: f64,
    /// Market price.
    pub market_price: f64,
    /// Black-market price implied by the queue.
    pub shadow_price: f64,
    /// Quota rate: planned collection as a share of estimated need.
    pub quota_rate: f64,
}

/// Flags that remember which log-worthy conditions already hold.
#[derive(Default)]
struct Flags {
    arbitrage: [bool; GOOD_COUNT],
    queue: [bool; GOOD_COUNT],
    underreport: [bool; GOOD_COUNT],
    gap: [bool; GOOD_COUNT],
    free_riding: Vec<bool>,
}

/// Intermediate results of one tick.
#[derive(Default)]
struct Flow {
    rec: Vec<ChannelOutcome>,
    red: Vec<ChannelOutcome>,
    mkt: Vec<ChannelOutcome>,
    /// Planned goods each group received (before diversion), excluding its own retained share.
    received: GoodGroup,
    diverted: GoodGroup,
    market_supply: GoodGroup,
    black_take: GoodGroup,
    black_unsold: GoodGroup,
    active: [bool; GOOD_COUNT],
    trade_price: [f64; GOOD_COUNT],
    plan_price: [f64; GOOD_COUNT],
    shadow: [f64; GOOD_COUNT],
    black_volume: [f64; GOOD_COUNT],
    market_unfilled: [f64; GOOD_COUNT],
    market_demand: [f64; GOOD_COUNT],
    income: GroupVals,
    spend: GroupVals,
    arbitrage: GroupVals,
    unaffordable: f64,
}

/// The lab economy and its player controls.
pub struct Economy {
    goods: [GoodSpec; GOOD_COUNT],
    groups: [GroupSpec; GROUP_COUNT],
    mix: [f64; SOLVER_COUNT],
    states: [GoodState; GOOD_COUNT],
    priority: [u8; GROUP_COUNT],
    monitoring: u8,
    harvest: f64,
    ratchet: GoodGroup,
    wealth: GroupVals,
    rng: RngSplitMix,
    tick: u32,
    report: Report,
    log: Vec<LogEvent>,
    flags: Flags,
}

impl Economy {
    /// Creates the default valley economy with an even allocation mix.
    pub fn new(seed: u64) -> Self {
        let goods = default_goods();
        let groups = default_groups();
        let states = std::array::from_fn(|g| GoodState {
            regime: PriceRegime::Unified,
            plan_price: goods[g].ref_price,
            market_price: goods[g].ref_price,
            shadow_price: goods[g].ref_price,
            quota_rate: 1.0,
        });
        let wealth = std::array::from_fn(|i| groups[i].wealth * groups[i].pop);
        let priority = std::array::from_fn(|i| groups[i].priority);
        let mut economy = Self {
            goods,
            groups,
            mix: [1.0 / 3.0; SOLVER_COUNT],
            states,
            priority,
            monitoring: 0,
            harvest: 1.0,
            ratchet: [[0.05; GROUP_COUNT]; GOOD_COUNT],
            wealth,
            rng: RngSplitMix::new(seed),
            tick: 0,
            report: Report::default(),
            log: Vec::new(),
            flags: Flags::default(),
        };
        economy.flags.free_riding = vec![false; economy.kin_count()];
        economy.step();
        economy.log.clear();
        economy.tick = 0;
        economy
    }

    /// Advances one tick.
    pub fn step(&mut self) {
        self.tick += 1;
        self.harvest += (1.0 - self.harvest) * 0.25;
        let weights = self.sector_weights();
        let output = self.produce(&weights);
        let mut flow = Flow::default();
        let sigma = self.knowledge_sigma(&weights);
        self.solve_planned_and_shared(&weights, &output, sigma, &mut flow);
        self.divert_planned(&weights, &mut flow);
        self.solve_market(&weights, &output, &mut flow);
        self.settle(&weights, &output, sigma, &flow);
        self.update_prices_and_ratchets(&weights, &output, &flow);
        self.log_transitions();
    }

    // ----- accessors -----

    /// Current tick (0 before the first step).
    pub fn tick(&self) -> u32 {
        self.tick
    }
    /// Outcome of the last tick.
    pub fn report(&self) -> &Report {
        &self.report
    }
    /// Event log, oldest first.
    pub fn log(&self) -> &[LogEvent] {
        &self.log
    }
    /// Allocation mix (reciprocity, redistribution, market).
    pub fn mix(&self) -> [f64; SOLVER_COUNT] {
        self.mix
    }
    /// Good specifications.
    pub fn goods(&self) -> &[GoodSpec; GOOD_COUNT] {
        &self.goods
    }
    /// Group specifications.
    pub fn groups(&self) -> &[GroupSpec; GROUP_COUNT] {
        &self.groups
    }
    /// Sector state of a good.
    pub fn state(&self, good: Good) -> &GoodState {
        &self.states[good.index()]
    }
    /// Plan priority tier of a group.
    pub fn priority(&self, group: usize) -> u8 {
        self.priority[group]
    }
    /// Audit level (0..=4).
    pub fn monitoring(&self) -> u8 {
        self.monitoring
    }
    /// Current grain harvest factor (1 is normal).
    pub fn harvest(&self) -> f64 {
        self.harvest
    }
    /// Effective monitoring capacity `N_c` of a kin community.
    pub fn community_capacity(&self) -> f64 {
        BASE_COMMUNITY * (1.0 + 0.35 * f64::from(self.monitoring))
    }

    // ----- player actions -----

    /// Moves `delta` of the mix weight onto `kind`, scaling the other two proportionally.
    pub fn nudge_mix(&mut self, kind: SolverKind, delta: f64) {
        let k = kind.index();
        let target = (self.mix[k] + delta).clamp(0.0, 1.0);
        let others: f64 = (0..SOLVER_COUNT)
            .filter(|&j| j != k)
            .map(|j| self.mix[j])
            .sum();
        for j in (0..SOLVER_COUNT).filter(|&j| j != k) {
            self.mix[j] = if others > 1e-9 {
                self.mix[j] / others * (1.0 - target)
            } else {
                (1.0 - target) / (SOLVER_COUNT - 1) as f64
            };
        }
        self.mix[k] = target;
        self.record(EventKind::MixChanged(self.mix));
    }

    /// Sets the mix directly (weights are normalized).
    pub fn set_mix(&mut self, mix: [f64; SOLVER_COUNT]) {
        let total: f64 = mix.iter().sum();
        if total > 0.0 {
            self.mix = mix.map(|m| m / total);
            self.record(EventKind::MixChanged(self.mix));
        }
    }

    /// Changes a good's quota rate by `delta`, within 0.2..=1.6.
    pub fn adjust_quota(&mut self, good: Good, delta: f64) {
        let state = &mut self.states[good.index()];
        state.quota_rate = (state.quota_rate + delta).clamp(0.2, 1.6);
        let rate = state.quota_rate;
        self.record(EventKind::QuotaChanged(good, rate));
    }

    /// Multiplies a good's plan price by `factor`, within 0.2..=5 times its reference price.
    pub fn scale_plan_price(&mut self, good: Good, factor: f64) {
        let reference = self.goods[good.index()].ref_price;
        let state = &mut self.states[good.index()];
        state.plan_price = (state.plan_price * factor).clamp(0.2 * reference, 5.0 * reference);
        let price = state.plan_price;
        self.record(EventKind::PlanPriceChanged(good, price));
    }

    /// Cycles a good's price regime.
    pub fn cycle_regime(&mut self, good: Good) {
        let state = &mut self.states[good.index()];
        state.regime = state.regime.next();
        if state.regime == PriceRegime::DualTrack {
            state.plan_price = state.market_price;
        }
        let regime = state.regime;
        self.record(EventKind::RegimeChanged(good, regime));
    }

    /// Changes the audit level; audits cost attention that the planner needs.
    pub fn adjust_monitoring(&mut self, delta: i8) {
        let level =
            (i16::from(self.monitoring) + i16::from(delta)).clamp(0, i16::from(MAX_MONITORING));
        self.monitoring = level as u8;
        self.record(EventKind::MonitoringChanged(self.monitoring));
    }

    /// Moves a group to the next plan priority tier (0 is served first).
    pub fn cycle_priority(&mut self, group: usize) {
        self.priority[group] = (self.priority[group] + 1) % TIER_COUNT;
        self.record(EventKind::PriorityChanged(group, self.priority[group]));
    }

    /// Halves the grain harvest; it recovers over the next ticks.
    pub fn harvest_shock(&mut self) {
        self.harvest = 0.5;
        self.record(EventKind::HarvestShock);
    }

    // ----- model -----

    fn record(&mut self, kind: EventKind) {
        self.log.push(LogEvent {
            tick: self.tick,
            kind,
        });
        if self.log.len() > LOG_CAPACITY {
            self.log.remove(0);
        }
    }

    fn kin_count(&self) -> usize {
        self.groups.iter().map(|g| g.kin).max().unwrap_or(0) + 1
    }

    fn attention_used(&self) -> f64 {
        ATTENTION_PER_LEVEL * f64::from(self.monitoring)
    }

    fn audit_factor(&self) -> f64 {
        1.0 - 0.2 * f64::from(self.monitoring)
    }

    fn infra(&self) -> f64 {
        0.5 + 0.1 * f64::from(self.monitoring)
    }

    /// Blend weights `w_k = a_k u_k / sum` per good (Economy.md §5.4).
    fn sector_weights(&self) -> [[f64; SOLVER_COUNT]; GOOD_COUNT] {
        std::array::from_fn(|g| {
            let raw: [f64; SOLVER_COUNT] =
                std::array::from_fn(|k| self.mix[k] * self.goods[g].aptitude[k]);
            let total: f64 = raw.iter().sum();
            raw.map(|r| if total > 0.0 { r / total } else { 0.0 })
        })
    }

    /// Planner knowledge error `sigma = sigma_0 * sqrt(|G_p| / C_info)`.
    fn knowledge_sigma(&self, weights: &[[f64; SOLVER_COUNT]; GOOD_COUNT]) -> f64 {
        let planned = weights.iter().filter(|w| w[1] > 0.05).count() as f64;
        let capacity = INFO_CAPACITY * (1.0 - self.attention_used());
        SIGMA0 * (planned.max(1.0) / capacity).sqrt()
    }

    fn need_total(&self, good: usize, group: usize) -> f64 {
        self.groups[group].need[good] * self.groups[group].pop
    }

    fn plan_price_effective(&self, good: usize) -> f64 {
        let state = &self.states[good];
        match state.regime {
            PriceRegime::Unified => state.market_price,
            _ => state.plan_price,
        }
    }

    fn trade_price_effective(&self, good: usize) -> f64 {
        let state = &self.states[good];
        match state.regime {
            PriceRegime::Controlled => state.plan_price,
            _ => state.market_price,
        }
    }

    /// Output per good and group, scaled by harvest, producer price response and a little noise.
    fn produce(&mut self, weights: &[[f64; SOLVER_COUNT]; GOOD_COUNT]) -> GoodGroup {
        let mut output = [[0.0; GROUP_COUNT]; GOOD_COUNT];
        for g in 0..GOOD_COUNT {
            let reference = self.goods[g].ref_price;
            let w = weights[g];
            let effective = w[2] * self.trade_price_effective(g)
                + w[1] * self.plan_price_effective(g)
                + w[0] * reference;
            let response = (effective / reference)
                .powf(SUPPLY_ELASTICITY)
                .clamp(0.6, 1.5);
            let climate = if g == Good::Grain.index() {
                self.harvest
            } else {
                1.0
            };
            for i in 0..GROUP_COUNT {
                let noise = 1.0 + (self.rng.next_f64() - 0.5) * 0.1;
                output[g][i] = self.groups[i].pop
                    * self.groups[i].productivity[g]
                    * climate
                    * response
                    * noise;
            }
        }
        output
    }

    fn solver_context(&mut self, good: usize, sigma: f64) -> SolverContext {
        let audit = self.audit_factor();
        let mut noise = [0.0; GROUP_COUNT];
        for n in noise.iter_mut() {
            *n = (self.rng.next_f64() + self.rng.next_f64() + self.rng.next_f64() - 1.5) * 2.0;
        }
        SolverContext {
            community_capacity: self.community_capacity(),
            quota_rate: self.states[good].quota_rate,
            knowledge_sigma: sigma,
            noise,
            underreport: self.ratchet[good].map(|r| r * audit),
            overreport: self.ratchet[good].map(|r| 0.5 * r * audit),
            priority: self.priority,
            infra: self.infra(),
        }
    }

    fn scaled(values: &GroupVals, factor: f64) -> GroupVals {
        values.map(|v| v * factor)
    }

    /// Reciprocity and redistribution solve first, as in the layered order of Economy.md §5.4.
    fn solve_planned_and_shared(
        &mut self,
        weights: &[[f64; SOLVER_COUNT]; GOOD_COUNT],
        output: &GoodGroup,
        sigma: f64,
        flow: &mut Flow,
    ) {
        for g in 0..GOOD_COUNT {
            let ctx = self.solver_context(g, sigma);
            let need: GroupVals = std::array::from_fn(|i| self.need_total(g, i));
            let mut outcomes = Vec::with_capacity(2);
            for (k, solver) in [
                (0, &ReciprocitySolver as &dyn Solver),
                (1, &RedistributionSolver as &dyn Solver),
            ] {
                let input = ChannelInput {
                    groups: &self.groups,
                    supply: Self::scaled(&output[g], weights[g][k]),
                    wanted: Self::scaled(&need, weights[g][k]),
                    ctx: &ctx,
                };
                outcomes.push(solver.solve(&input));
            }
            let red = outcomes.pop().unwrap_or_default();
            let rec = outcomes.pop().unwrap_or_default();
            for i in 0..GROUP_COUNT {
                let retained = output[g][i] * weights[g][1] - red.delivered[i];
                flow.received[g][i] = (red.alloc[i] - retained).max(0.0);
            }
            flow.rec.push(rec);
            flow.red.push(red);
        }
    }

    /// Connected groups resell planned goods where a price wedge exists (arbitrage or black market).
    fn divert_planned(&mut self, weights: &[[f64; SOLVER_COUNT]; GOOD_COUNT], flow: &mut Flow) {
        let audit = (1.0 - 0.18 * f64::from(self.monitoring)).max(0.28);
        for g in 0..GOOD_COUNT {
            flow.active[g] = weights[g][2] > 1e-9;
            let state = &self.states[g];
            if !flow.active[g] || state.regime == PriceRegime::Unified {
                continue;
            }
            let open_price = if state.regime == PriceRegime::Controlled {
                state.shadow_price
            } else {
                state.market_price
            };
            let wedge = ((open_price - state.plan_price) / open_price).clamp(0.0, 0.9);
            for i in 0..GROUP_COUNT {
                let share = wedge * self.groups[i].connection * audit;
                let moved = share * flow.received[g][i];
                flow.diverted[g][i] = moved;
                flow.red[g].alloc[i] -= moved;
            }
        }
    }

    /// Plan payments to producers and plan spending of consumers, at the plan price.
    fn plan_flows(&self, flow: &Flow) -> (GroupVals, GroupVals) {
        let mut plan_income = [0.0; GROUP_COUNT];
        let mut spend_plan = [0.0; GROUP_COUNT];
        for i in 0..GROUP_COUNT {
            for g in 0..GOOD_COUNT {
                plan_income[i] += flow.plan_price[g] * flow.red[g].delivered[i];
                spend_plan[i] += flow.plan_price[g] * flow.received[g][i];
            }
        }
        (plan_income, spend_plan)
    }

    /// Income of every group: plan payments, market revenue net of rent and capital levies, and their proceeds.
    fn incomes(&self, plan_income: &GroupVals, revenue: &GroupVals) -> GroupVals {
        let total: f64 = revenue.iter().sum();
        let rent_rate = RENT_LEVY * (1.0 - self.mix[0]);
        let capital_rate = CAPITAL_LEVY * self.mix[2];
        let rent_weight: GroupVals =
            std::array::from_fn(|i| self.groups[i].rent * self.groups[i].pop);
        let rent_total: f64 = rent_weight.iter().sum();
        let wealth_total: f64 = self.wealth.iter().sum();
        let share = |weight: f64, sum: f64| if sum > 0.0 { weight / sum } else { 0.0 };
        std::array::from_fn(|i| {
            plan_income[i]
                + revenue[i] * (1.0 - rent_rate - capital_rate)
                + total * rent_rate * share(rent_weight[i], rent_total)
                + total * capital_rate * share(self.wealth[i], wealth_total)
        })
    }

    /// Stone-Geary demand with subsistence `gamma` and budget `m` over the goods in `mask`.
    fn stone_geary(
        &self,
        budget: f64,
        prices: &[f64; GOOD_COUNT],
        gamma: &[f64; GOOD_COUNT],
        mask: &[bool; GOOD_COUNT],
    ) -> [f64; GOOD_COUNT] {
        let committed: f64 = (0..GOOD_COUNT)
            .filter(|&g| mask[g])
            .map(|g| prices[g] * gamma[g])
            .sum();
        let beta_sum: f64 = (0..GOOD_COUNT)
            .filter(|&g| mask[g])
            .map(|g| self.goods[g].budget_share)
            .sum();
        std::array::from_fn(|g| {
            if !mask[g] {
                0.0
            } else if budget >= committed {
                gamma[g] + self.goods[g].budget_share / beta_sum * (budget - committed) / prices[g]
            } else {
                gamma[g] * budget / committed
            }
        })
    }

    /// Market demand of every group; rationed controlled goods push leftover budget onto free goods.
    fn market_demand(
        &self,
        budget: &GroupVals,
        prices: &[f64; GOOD_COUNT],
        gamma: &GoodGroup,
        flow: &Flow,
        ration: &[f64; GOOD_COUNT],
    ) -> (GoodGroup, f64) {
        let mut demand = [[0.0; GROUP_COUNT]; GOOD_COUNT];
        let mut shortfall = 0.0;
        let controlled: [bool; GOOD_COUNT] =
            std::array::from_fn(|g| self.states[g].regime == PriceRegime::Controlled);
        for i in 0..GROUP_COUNT {
            let gamma_i: [f64; GOOD_COUNT] = std::array::from_fn(|g| gamma[g][i]);
            let mut x = self.stone_geary(budget[i], prices, &gamma_i, &flow.active);
            let spent_controlled: f64 = (0..GOOD_COUNT)
                .filter(|&g| flow.active[g] && controlled[g])
                .map(|g| prices[g] * ration[g] * x[g])
                .sum();
            let any_rationed =
                (0..GOOD_COUNT).any(|g| flow.active[g] && controlled[g] && ration[g] < 1.0);
            if any_rationed {
                let free: [bool; GOOD_COUNT] =
                    std::array::from_fn(|g| flow.active[g] && !controlled[g]);
                let rest = (budget[i] - spent_controlled).max(0.0);
                let free_x = self.stone_geary(rest, prices, &gamma_i, &free);
                for g in (0..GOOD_COUNT).filter(|&g| free[g]) {
                    x[g] = free_x[g];
                }
            }
            for g in 0..GOOD_COUNT {
                demand[g][i] = x[g];
                if flow.active[g] {
                    shortfall += (gamma_i[g] - x[g]).max(0.0) * self.goods[g].ref_price;
                }
            }
        }
        (demand, shortfall)
    }

    /// Tatonnement over the market channel with income-driven demand; then the black market.
    fn solve_market(
        &mut self,
        weights: &[[f64; SOLVER_COUNT]; GOOD_COUNT],
        output: &GoodGroup,
        flow: &mut Flow,
    ) {
        for g in 0..GOOD_COUNT {
            flow.plan_price[g] = self.plan_price_effective(g);
            flow.trade_price[g] = self.trade_price_effective(g);
            flow.shadow[g] = flow.trade_price[g];
            flow.mkt.push(ChannelOutcome::default());
            for i in 0..GROUP_COUNT {
                let to_market = if self.states[g].regime == PriceRegime::Controlled {
                    0.0
                } else {
                    flow.diverted[g][i]
                };
                flow.market_supply[g][i] = if flow.active[g] {
                    weights[g][2] * output[g][i] + to_market
                } else {
                    0.0
                };
            }
        }
        let (plan_income, spend_plan) = self.plan_flows(flow);
        flow.income = plan_income;
        flow.spend = spend_plan;
        if !flow.active.iter().any(|&a| a) {
            return;
        }
        let gamma = self.residual_need(flow);
        let mut sold = flow.market_supply;
        let mut ration = [1.0; GOOD_COUNT];
        let mut price = flow.trade_price;
        let mut budget = [0.0; GROUP_COUNT];
        for _ in 0..PRICE_ITERATIONS {
            flow.trade_price = price;
            let revenue: GroupVals = std::array::from_fn(|i| {
                (0..GOOD_COUNT)
                    .filter(|&g| flow.active[g])
                    .map(|g| price[g] * sold[g][i])
                    .sum()
            });
            flow.income = self.incomes(&plan_income, &revenue);
            for i in 0..GROUP_COUNT {
                budget[i] = (flow.income[i] - spend_plan[i]).max(0.0)
                    * (1.0 - self.groups[i].save_rate)
                    + WEALTH_SPENDING * self.wealth[i];
            }
            let (demand, shortfall) = self.market_demand(&budget, &price, &gamma, flow, &ration);
            flow.unaffordable = shortfall;
            for g in (0..GOOD_COUNT).filter(|&g| flow.active[g]) {
                let ctx = self.solver_context_light();
                let input = ChannelInput {
                    groups: &self.groups,
                    supply: flow.market_supply[g],
                    wanted: demand[g],
                    ctx: &ctx,
                };
                let outcome = MarketSolver.solve(&input);
                sold[g] = outcome.sold;
                let supply: f64 = flow.market_supply[g].iter().sum();
                let want: f64 = demand[g].iter().sum();
                ration[g] = if want > 0.0 {
                    (supply / want).min(1.0)
                } else {
                    1.0
                };
                flow.market_demand[g] = want;
                if self.states[g].regime != PriceRegime::Controlled && supply + want > 0.0 {
                    let factor = 1.0 + PRICE_SPEED * outcome.excess_demand / (supply + want);
                    let reference = self.goods[g].ref_price;
                    price[g] = (price[g] * factor)
                        .clamp(PRICE_BOUNDS.0 * reference, PRICE_BOUNDS.1 * reference);
                }
                flow.mkt[g] = outcome;
            }
        }
        for i in 0..GROUP_COUNT {
            let spent: f64 = (0..GOOD_COUNT)
                .filter(|&g| flow.active[g])
                .map(|g| flow.trade_price[g] * flow.mkt[g].alloc[i])
                .sum();
            flow.spend[i] += spent;
        }
        let revenue: GroupVals = std::array::from_fn(|i| {
            (0..GOOD_COUNT)
                .filter(|&g| flow.active[g])
                .map(|g| flow.trade_price[g] * flow.mkt[g].sold[i])
                .sum()
        });
        flow.income = self.incomes(&plan_income, &revenue);
        for g in (0..GOOD_COUNT).filter(|&g| flow.active[g]) {
            flow.market_unfilled[g] = flow.mkt[g].unfilled.iter().sum();
            self.states[g].market_price = if self.states[g].regime == PriceRegime::Controlled {
                self.states[g].plan_price
            } else {
                price[g]
            };
        }
        for g in (0..GOOD_COUNT).filter(|&g| flow.active[g]) {
            let margin = flow.trade_price[g] - flow.plan_price[g];
            if self.states[g].regime == PriceRegime::DualTrack && margin > 0.0 {
                for i in 0..GROUP_COUNT {
                    flow.arbitrage[i] += margin * flow.diverted[g][i];
                }
            }
        }
        self.run_black_market(flow, &budget);
    }

    /// A market call needs no planner context; this builds an empty one.
    fn solver_context_light(&self) -> SolverContext {
        SolverContext {
            community_capacity: BASE_COMMUNITY,
            quota_rate: 0.0,
            knowledge_sigma: 0.0,
            noise: [0.0; GROUP_COUNT],
            underreport: [0.0; GROUP_COUNT],
            overreport: [0.0; GROUP_COUNT],
            priority: self.priority,
            infra: 1.0,
        }
    }

    /// Need left after reciprocity and the plan: the tradable residual (Economy.md §5.4 step 5).
    fn residual_need(&self, flow: &Flow) -> GoodGroup {
        let mut gamma = [[0.0; GROUP_COUNT]; GOOD_COUNT];
        for g in (0..GOOD_COUNT).filter(|&g| flow.active[g]) {
            for i in 0..GROUP_COUNT {
                let held = flow.rec[g].alloc[i] + flow.red[g].alloc[i];
                gamma[g][i] = (self.need_total(g, i) - held).max(0.0);
            }
        }
        gamma
    }

    /// Goods diverted from price-controlled plans are sold at the implied shadow price to the richest queuers.
    fn run_black_market(&mut self, flow: &mut Flow, budget: &GroupVals) {
        for g in (0..GOOD_COUNT).filter(|&g| flow.active[g]) {
            if self.states[g].regime != PriceRegime::Controlled {
                continue;
            }
            let supply: f64 = flow.market_supply[g].iter().sum();
            let queue = flow.market_unfilled[g];
            let plan = self.states[g].plan_price;
            let shadow = (plan * (1.0 + 2.0 * queue / supply.max(1e-9))).min(6.0 * plan);
            flow.shadow[g] = shadow;
            let volume: f64 = flow.diverted[g].iter().sum();
            let mut order: Vec<usize> = (0..GROUP_COUNT).collect();
            order.sort_by(|&a, &b| {
                let pa = flow.income[a] / self.groups[a].pop;
                let pb = flow.income[b] / self.groups[b].pop;
                pb.total_cmp(&pa)
            });
            let mut remaining = volume;
            for i in order {
                let liquid = (budget[i] - flow.spend[i]).max(0.0) + 0.1 * self.wealth[i];
                let take = flow.mkt[g].unfilled[i]
                    .min(remaining)
                    .min(liquid / shadow.max(1e-9));
                flow.black_take[g][i] = take;
                flow.spend[i] += take * shadow;
                remaining -= take;
            }
            let sold = volume - remaining;
            flow.black_volume[g] = sold;
            for i in 0..GROUP_COUNT {
                if volume > 0.0 {
                    let share = flow.diverted[g][i] / volume;
                    flow.income[i] += shadow * sold * share;
                    flow.arbitrage[i] += (shadow - plan) * sold * share;
                    flow.black_unsold[g][i] = remaining * share;
                }
            }
        }
    }

    /// Settles consumption, wealth, welfare and the report.
    fn settle(
        &mut self,
        weights: &[[f64; SOLVER_COUNT]; GOOD_COUNT],
        output: &GoodGroup,
        sigma: f64,
        flow: &Flow,
    ) {
        let mut consumption = [[0.0; GROUP_COUNT]; GOOD_COUNT];
        for g in 0..GOOD_COUNT {
            for i in 0..GROUP_COUNT {
                let unsold = (flow.market_supply[g][i] - flow.mkt[g].sold[i]).max(0.0);
                consumption[g][i] = flow.rec[g].alloc[i]
                    + flow.red[g].alloc[i]
                    + flow.mkt[g].alloc[i]
                    + flow.black_take[g][i]
                    + flow.black_unsold[g][i]
                    + unsold;
            }
        }
        self.update_wealth(flow);
        self.fill_report(weights, output, sigma, flow, &consumption);
    }

    fn update_wealth(&mut self, flow: &Flow) {
        let mut wealth = self.wealth;
        for i in 0..GROUP_COUNT {
            let net = flow.income[i] - flow.spend[i];
            wealth[i] = (wealth[i] + net).max(0.0);
        }
        let population: f64 = self.groups.iter().map(|g| g.pop).sum();
        let mean = wealth.iter().sum::<f64>() / population;
        let levelling = 0.06 * self.mix[0] + 0.04 * self.mix[1];
        for i in 0..GROUP_COUNT {
            let excess = (wealth[i] / self.groups[i].pop / mean.max(1e-9) - 1.0).max(0.0);
            wealth[i] *= 1.0 - (levelling * excess).min(0.25);
        }
        self.wealth = wealth;
    }

    fn fill_report(
        &mut self,
        weights: &[[f64; SOLVER_COUNT]; GOOD_COUNT],
        output: &GoodGroup,
        sigma: f64,
        flow: &Flow,
        consumption: &GoodGroup,
    ) {
        let mut report = Report::default();
        let mut losses = Losses::default();
        let mut reported_value = 0.0;
        let mut true_value = 0.0;
        let mut target_value = 0.0;
        let mut queue_value = 0.0;
        let mut demand_value = 0.0;
        let mut price_numerator = 0.0;
        let mut price_denominator = 0.0;
        for g in 0..GOOD_COUNT {
            let reference = self.goods[g].ref_price;
            let red = &flow.red[g];
            let plan_demand =
                (0..GROUP_COUNT).map(|i| self.need_total(g, i)).sum::<f64>() * weights[g][1];
            let queue = red.unfilled.iter().sum::<f64>() + flow.market_unfilled[g];
            let demand = plan_demand + flow.market_demand[g];
            let delivered: f64 = red.delivered.iter().sum();
            let supply: f64 = output[g].iter().sum();
            let producers = (0..GROUP_COUNT)
                .filter(|&i| output[g][i] > 0.0)
                .count()
                .max(1);
            let underreport = (0..GROUP_COUNT)
                .filter(|&i| output[g][i] > 0.0)
                .map(|i| self.ratchet[g][i])
                .sum::<f64>()
                / producers as f64;
            report.goods[g] = GoodReport {
                supply,
                demand,
                queue,
                unfilled_share: if demand > 0.0 { queue / demand } else { 0.0 },
                weights: weights[g],
                trade_price: flow.trade_price[g],
                shadow_price: flow.shadow[g],
                plan_target: red.plan_target,
                plan_reported: red.reported,
                plan_true: delivered,
                diverted: flow.diverted[g].iter().sum(),
                underreport,
            };
            if weights[g][1] > 0.05 {
                reported_value += reference * red.reported;
                true_value += reference * delivered;
                target_value += reference * red.plan_target;
            }
            losses.free_riding += reference * flow.rec[g].lost;
            losses.leakage += reference * red.leaked;
            losses.mismatch += reference * red.mismatch;
            losses.queued += reference * queue;
            losses.diverted += reference * flow.diverted[g].iter().sum::<f64>();
            queue_value += reference * queue;
            demand_value += reference * demand;
            let basket: f64 = (0..GROUP_COUNT).map(|i| self.need_total(g, i)).sum();
            price_numerator += flow.trade_price[g] * basket;
            price_denominator += reference * basket;
        }
        losses.unaffordable = flow.unaffordable;
        self.fill_group_reports(&mut report, flow, consumption);
        report.fulfilment_reported = (target_value > 0.0).then(|| reported_value / target_value);
        report.fulfilment_true = (target_value > 0.0).then(|| true_value / target_value);
        report.shortage_index = if demand_value > 0.0 {
            queue_value / demand_value
        } else {
            0.0
        };
        report.price_index = price_numerator / price_denominator.max(1e-9);
        report.losses = losses;
        report.knowledge_sigma = sigma;
        report.planned_goods = weights.iter().filter(|w| w[1] > 0.05).count();
        report.attention_used = self.attention_used();
        report.community_loss = self.community_losses();
        self.report = report;
    }

    fn fill_group_reports(&self, report: &mut Report, flow: &Flow, consumption: &GoodGroup) {
        let population: f64 = self.groups.iter().map(|g| g.pop).sum();
        let mut per_capita = [0.0; GROUP_COUNT];
        let mut wealth_per_capita = [0.0; GROUP_COUNT];
        for i in 0..GROUP_COUNT {
            let pop = self.groups[i].pop;
            let mut met = [0.0; GOOD_COUNT];
            let (mut score, mut weight) = (0.0, 0.0);
            for g in 0..GOOD_COUNT {
                let need = self.need_total(g, i);
                if need > 0.0 {
                    met[g] = (consumption[g][i] / need).min(1.0);
                    score += self.goods[g].welfare_weight * met[g];
                    weight += self.goods[g].welfare_weight;
                }
            }
            per_capita[i] = (0..GOOD_COUNT)
                .map(|g| consumption[g][i] * self.goods[g].ref_price)
                .sum::<f64>()
                / pop;
            wealth_per_capita[i] = self.wealth[i] / pop;
            report.groups[i] = GroupReport {
                welfare: if weight > 0.0 { score / weight } else { 0.0 },
                met,
                income: flow.income[i] / pop,
                wealth: wealth_per_capita[i],
                consumption: per_capita[i],
                arbitrage: flow.arbitrage[i] / pop,
            };
        }
        let weights: GroupVals = std::array::from_fn(|i| self.groups[i].pop / population);
        report.welfare_mean = (0..GROUP_COUNT)
            .map(|i| weights[i] * report.groups[i].welfare)
            .sum();
        report.welfare_min = report.groups.iter().map(|g| g.welfare).fold(1.0, f64::min);
        report.gini_consumption = weighted_gini(&per_capita, &weights);
        report.gini_wealth = weighted_gini(&wealth_per_capita, &weights);
    }

    fn community_losses(&self) -> Vec<f64> {
        (0..self.kin_count())
            .map(|kin| {
                let size: f64 = self
                    .groups
                    .iter()
                    .filter(|g| g.kin == kin)
                    .map(|g| g.pop)
                    .sum();
                free_rider_loss(size, self.community_capacity())
            })
            .collect()
    }

    /// Pulls the nominal level of free market prices back toward the reference basket (money is neutral here).
    fn anchor_price_level(&mut self) {
        let basket = |economy: &Self, price: &dyn Fn(usize) -> f64| -> f64 {
            (0..GOOD_COUNT)
                .map(|g| {
                    price(g)
                        * (0..GROUP_COUNT)
                            .map(|i| economy.need_total(g, i))
                            .sum::<f64>()
                })
                .sum()
        };
        let reference = basket(self, &|g| self.goods[g].ref_price);
        let current = basket(self, &|g| self.states[g].market_price);
        let factor = (reference / current.max(1e-9)).powf(PRICE_ANCHOR);
        for g in 0..GOOD_COUNT {
            if self.states[g].regime != PriceRegime::Controlled {
                self.states[g].market_price *= factor;
            }
        }
    }

    /// Updates the plan price tracking, shadow prices and the reporting ratchet (Weitzman, 1980).
    fn update_prices_and_ratchets(
        &mut self,
        weights: &[[f64; SOLVER_COUNT]; GOOD_COUNT],
        output: &GoodGroup,
        flow: &Flow,
    ) {
        let decay = 0.015 + 0.02 * f64::from(self.monitoring);
        self.anchor_price_level();
        for g in 0..GOOD_COUNT {
            let state = &mut self.states[g];
            state.shadow_price = flow.shadow[g];
            if state.regime == PriceRegime::Unified {
                state.plan_price = state.market_price;
            }
            let damping = if state.regime == PriceRegime::DualTrack {
                0.5
            } else {
                1.0
            };
            for i in (0..GROUP_COUNT).filter(|&i| output[g][i] > 0.0) {
                let channel = weights[g][1] * output[g][i];
                let burden = if channel > 0.0 {
                    flow.red[g].delivered[i] / channel
                } else {
                    0.0
                };
                let r = self.ratchet[g][i];
                let gain = 0.06 * burden * damping * (1.0 - r / 0.6);
                self.ratchet[g][i] = (r + gain - decay).clamp(0.0, 0.6);
            }
        }
    }

    fn log_transitions(&mut self) {
        let mut events = Vec::new();
        for (g, good) in Good::ALL.iter().copied().enumerate() {
            let r = &self.report.goods[g];
            let queue = if self.flags.queue[g] {
                r.unfilled_share > 0.04
            } else {
                r.unfilled_share > 0.10
            };
            let planned = r.weights[1] > 0.05;
            let gap = planned && r.plan_true > 0.0 && r.plan_reported / r.plan_true > 1.08;
            flip(
                &mut self.flags.arbitrage[g],
                r.diverted > 0.5,
                EventKind::ArbitrageStarted(good),
                Some(EventKind::ArbitrageEnded(good)),
                &mut events,
            );
            flip(
                &mut self.flags.queue[g],
                queue,
                EventKind::QueueFormed(good),
                Some(EventKind::QueueCleared(good)),
                &mut events,
            );
            flip(
                &mut self.flags.underreport[g],
                planned && r.underreport > 0.2,
                EventKind::UnderreportingGrew(good),
                None,
                &mut events,
            );
            flip(
                &mut self.flags.gap[g],
                gap,
                EventKind::ReportGap(good),
                None,
                &mut events,
            );
        }
        for kin in 0..self.flags.free_riding.len() {
            let high = self.report.community_loss[kin] > 0.4 && self.mix[0] > 0.15;
            flip(
                &mut self.flags.free_riding[kin],
                high,
                EventKind::FreeRidingRose(kin),
                None,
                &mut events,
            );
        }
        for event in events {
            self.record(event);
        }
    }
}

/// Records `up` when `now` turns true and `down` (if any) when it turns false.
fn flip(
    flag: &mut bool,
    now: bool,
    up: EventKind,
    down: Option<EventKind>,
    events: &mut Vec<EventKind>,
) {
    if now != *flag {
        *flag = now;
        events.extend(if now { Some(up) } else { down });
    }
}

/// Gini coefficient of per-capita values `values` with population shares `shares`.
pub(super) fn weighted_gini(values: &[f64], shares: &[f64]) -> f64 {
    let mut order: Vec<usize> = (0..values.len()).collect();
    order.sort_by(|&a, &b| values[a].total_cmp(&values[b]));
    let total: f64 = order.iter().map(|&i| values[i] * shares[i]).sum();
    if total <= 0.0 {
        return 0.0;
    }
    let (mut cumulative, mut area) = (0.0, 0.0);
    for i in order {
        let next = cumulative + values[i] * shares[i] / total;
        area += shares[i] * (cumulative + next);
        cumulative = next;
    }
    (1.0 - area).clamp(0.0, 1.0)
}
