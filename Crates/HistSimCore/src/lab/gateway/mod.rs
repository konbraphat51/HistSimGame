//! Model of the Firm as Gateway lab: a trading house between two systems that value things differently.
//!
//! Prototypes PlayableFirms §6, StagesAndSystems §8.1-8.4 and InterRegimeExchange §3-4, §8 in reduced form.

mod appraisal;
mod season;
mod spec;
#[cfg(test)]
mod tests;

pub use appraisal::{Appraisal, HouseAppraisal, Projection, SideAppraisal, Strategic};
pub use spec::*;

use crate::rng::RngSplitMix;

/// Knowledge of Partner at the start of a channel (InterRegimeExchange §3).
pub const KNOWLEDGE_START: f64 = 0.1;
/// Yearly growth of Knowledge of Partner toward 1 just by keeping the channel open.
pub const KNOWLEDGE_GROWTH: f64 = 0.12;
/// Extra growth in a year in which a deal was actually done.
pub const KNOWLEDGE_DEAL_BONUS: f64 = 0.06;
/// Relative error of a side's gain estimate with no knowledge at all (the sigma of the estimate Ũ = U + eps).
pub const SIGMA_BASE: f64 = 0.45;
/// How fast the relative error shrinks with knowledge: sigma = SIGMA_BASE / (1 + factor * K).
pub const SIGMA_KNOWLEDGE_FACTOR: f64 = 5.0;
/// Share of the gap between current and target dependency closed each year (Hirschman 1945, reduced).
pub const DEPENDENCY_RATE: f64 = 0.3;
/// Scale of newly created dependency in the strategic term S_i.
pub const DEPENDENCY_SCALE: f64 = 10.0;
/// Scale of the allocation shift in the strategic term S_i (contamination aversion).
pub const CONTAMINATION_SCALE: f64 = 100.0;
/// Yearly information leakage per unit of relative volume, before quarantine.
pub const LEAK_RATE: f64 = 0.5;
/// Cap on the relative volume V / V_domestic used in the contamination formula.
pub const VOLUME_CAP: f64 = 1.0;
/// Starting wealth of the house, in its own books.
pub const HOUSE_START: f64 = 20.0;

/// Price of a machine tool on the plan's black market (StagesAndSystems §8.4 no. 3, "second, illegal price").
pub const BLACK_PRICE: f64 = 4.5;
/// Share of the black-market spread that the house keeps (the rest goes to the enterprise that diverts).
pub const BLACK_HOUSE_SHARE: f64 = 0.5;
/// Share of tools diverted to the black market at each policy level.
pub const DIVERSION_LEVELS: [f64; 4] = [0.0, 0.15, 0.30, 0.45];
/// Starting hard-currency reserve of the planned side.
pub const RESERVE_START: f64 = 30.0;
/// Starting shortage index of machine tools inside the plan (0 none, 1 acute).
pub const TOOLS_SHORTAGE_START: f64 = 0.6;
/// Yearly rebuild of the shortage (wear, plan growth).
pub const SHORTAGE_RECOVERY: f64 = 0.05;
/// Shortage relief per delivered tool.
pub const SHORTAGE_RELIEF: f64 = 0.015;
/// Slope of the plan's tool valuation: base value + slope * shortage (priority x shortage, InterRegimeExchange §3).
pub const TOOLS_SHORTAGE_SLOPE: f64 = 4.0;
/// Absolute clearing imbalance above which the partner demands settlement (StagesAndSystems §8.2 "accumulated imbalances").
pub const CLEARING_LIMIT: f64 = 25.0;
/// Share of the imbalance the house loses when it is forced to settle.
pub const CLEARING_LOSS: f64 = 0.3;
/// Chance of inspection per year when anything was diverted: base and per unit of diversion share.
pub const INSPECTION_BASE: f64 = 0.10;
/// Added inspection chance per unit of diversion share.
pub const INSPECTION_SLOPE: f64 = 0.6;
/// Fixed part of the fine for a caught diversion.
pub const FINE_BASE: f64 = 8.0;
/// Multiple of the illicit gain added to the fine.
pub const FINE_MULTIPLE: f64 = 3.0;

/// Carrying capacity of the fur animal stock.
pub const FUR_CAPACITY: f64 = 100.0;
/// Intrinsic growth rate of the fur animal stock (logistic).
pub const FUR_GROWTH: f64 = 0.35;
/// Starting fur animal stock.
pub const FUR_START: f64 = 70.0;
/// Fraction of the stock the hunters can take in one season at most.
pub const FUR_CATCHABLE: f64 = 0.6;
/// Interest rate of goods advanced on credit, per year.
pub const INTEREST: f64 = 0.2;
/// Price of one kettle in pelts, the unit of account the post made from the local staple.
pub const KETTLE_PELTS: f64 = 1.5;
/// Share of delivered pelts that service the old debt first.
pub const REPAYMENT_SHARE: f64 = 0.5;
/// Debt (in pelts) at which cohesion has fallen halfway to its floor.
pub const DEBT_HALF: f64 = 25.0;
/// Lowest cohesion reached under unbounded debt (1 - this is the maximum loss).
pub const COHESION_LOSS_MAX: f64 = 0.8;
/// Weight of the band's perceived sharing risk in its strategic term.
pub const SHARING_WEIGHT: f64 = 40.0;
/// Stock below which a heavily indebted band defaults.
pub const DEFAULT_STOCK: f64 = 12.0;
/// Debt above which depletion turns into default.
pub const DEFAULT_DEBT: f64 = 15.0;
/// Share of the debt written off when the band defaults.
pub const DEFAULT_SHARE: f64 = 0.25;

/// Starting clan loyalty of the confederation (the khan needs goods to keep the clans, Barfield 1989).
pub const LOYALTY_START: f64 = 0.7;
/// Value (in the khan's terms) the clans expect per year.
pub const CLAN_NEED_VALUE: f64 = 90.0;
/// Share of the gap between loyalty and the goods-supported level closed each year.
pub const LOYALTY_RATE: f64 = 0.5;
/// Base yearly raid chance.
pub const RAID_BASE: f64 = 0.03;
/// Raid chance added by unmet clan expectations, times (1 - loyalty)^2.
pub const RAID_UNMET: f64 = 0.55;
/// Raid chance added while the border market is closed.
pub const RAID_CLOSED: f64 = 0.2;
/// Loyalty regained from plunder after a raid.
pub const RAID_PLUNDER_LOYALTY: f64 = 0.3;
/// Share of the house's wealth lost in a raid.
pub const RAID_HOUSE_LOSS: f64 = 0.2;
/// Yearly chance that the court closes the market by edict while it is open.
pub const EDICT_CHANCE: f64 = 0.07;
/// Status the court gains from dressing payments as gifts to a "vassal" (strategic term).
pub const DRESS_COURT_PRESTIGE: f64 = 4.0;
/// Rank the khan gives up by accepting the vassal dress (strategic term).
pub const DRESS_KHAN_COST: f64 = 2.0;

/// The house's own books.
#[derive(Clone, Debug)]
pub struct House {
    /// Accumulated wealth in house units.
    pub wealth: f64,
    /// Net result of the last season.
    pub last_gain: f64,
}

/// Hidden and visible state of the plan x market encounter.
#[derive(Clone, Debug)]
pub struct PlanState {
    /// Hard-currency reserve of the planned side.
    pub reserve: f64,
    /// Shortage index of machine tools inside the plan.
    pub shortage: f64,
    /// Clearing imbalance in house units (positive: the planned side delivered more than it received).
    pub imbalance: f64,
    /// The licence is suspended this season after a caught diversion.
    pub suspended: bool,
    /// Tools diverted to the black market so far.
    pub diverted_total: f64,
    /// Tools diverted in the last season.
    pub diverted_last: f64,
    /// Delivery reliability the market side's cabinet sees (its only view of the plan).
    pub reliability: f64,
}

/// Hidden and visible state of the band x company encounter.
#[derive(Clone, Debug)]
pub struct BandState {
    /// Generated name of the post's trader (what the band sees).
    pub trader: String,
    /// Generated name of the unit of account made from the local staple.
    pub unit: String,
    /// The fur animal stock (true state; the band cannot perceive depletion).
    pub fur_stock: f64,
    /// Fur animals taken in the last season.
    pub last_catch: f64,
    /// Outstanding obligations in pelts.
    pub debt: f64,
    /// How willing hunters are to share (falls as private debts grow).
    pub cohesion: f64,
}

/// Hidden and visible state of the confederation x empire encounter.
#[derive(Clone, Debug)]
pub struct SteppeState {
    /// Generated names of the three clans.
    pub clans: [String; 3],
    /// The player keeps the border market open.
    pub market_open: bool,
    /// Years the court's edict keeps the market closed.
    pub edict_years: u32,
    /// Loyalty of the clans to the khan.
    pub loyalty: f64,
    /// Value the khan received last season, in his own terms.
    pub last_value: f64,
    /// Raids so far.
    pub raids: u32,
    /// Frontier damage suffered by the empire so far (arbitrary units).
    pub frontier_damage: f64,
}

/// Scenario-specific state.
#[derive(Clone, Debug)]
pub enum Extra {
    /// Plan x market.
    Plan(PlanState),
    /// Band x company.
    Band(BandState),
    /// Confederation x empire.
    Steppe(SteppeState),
}

/// Why the current basket cannot be traded.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Blocker {
    /// The licence was suspended after a caught diversion.
    LicenceSuspended,
    /// The border market is closed (edict or by choice).
    MarketClosed,
    /// The planned side cannot pay the cash it was offered to pay.
    NoHardCurrency {
        /// Cash the basket needs.
        needed: f64,
        /// Cash the plan holds (reserve plus cash received in the same basket).
        have: f64,
    },
    /// Nothing is in the basket.
    EmptyBasket,
}

/// Something that happened in a season, with the numbers that caused it.
#[derive(Clone, Debug)]
pub enum EventKind {
    /// Both sides accepted.
    Deal {
        /// The house's net result.
        house_gain: f64,
    },
    /// A side rejected the basket by its own valuation.
    Refused {
        /// The refusing side.
        side: Side,
        /// Its gain in its own terms.
        gain: f64,
        /// Its strategic terms.
        strategic: f64,
    },
    /// The season passed with no basket.
    Passed,
    /// Trade was impossible this season.
    Blocked(Blocker),
    /// The trapline delivered fewer pelts than asked.
    FursShort {
        /// Pelts asked for.
        wanted: u32,
        /// Pelts delivered.
        delivered: f64,
    },
    /// Inspection caught the diversion.
    Caught {
        /// Fine paid by the house.
        fine: f64,
    },
    /// The clearing imbalance forced a settlement.
    Clearing {
        /// The imbalance settled.
        imbalance: f64,
    },
    /// The band could not repay and the house wrote off debt.
    Default {
        /// Written off, in house units.
        written_off: f64,
    },
    /// Hunters share less than before.
    Sharing {
        /// New cohesion.
        cohesion: f64,
    },
    /// The confederation raided the border.
    Raid {
        /// The probability that was rolled.
        probability: f64,
        /// Clan loyalty at the time.
        loyalty: f64,
    },
    /// The court closed the market by edict.
    Edict,
}

/// An entry of the season log.
#[derive(Clone, Debug)]
pub struct Event {
    /// Year of the season (0-based).
    pub year: u32,
    /// What happened.
    pub kind: EventKind,
}

/// Result of proposing the basket.
#[derive(Clone, Debug, PartialEq)]
pub enum Outcome {
    /// Both sides accepted and the goods moved.
    Done,
    /// At least one side refused (listed); no goods moved.
    Refused(Vec<Side>),
    /// Trade was impossible; the season passed.
    Blocked(Blocker),
    /// The basket was empty; the season passed.
    Passed,
    /// The basket cannot be carried out; the season did not pass.
    Infeasible(Blocker),
}

/// The gateway simulation.
pub struct GatewaySim {
    pub(crate) spec: &'static ScenarioSpec,
    pub(crate) seed: u64,
    pub(crate) year: u32,
    pub(crate) basket: Vec<u32>,
    pub(crate) policy: usize,
    pub(crate) knowledge: [f64; 2],
    pub(crate) allocation: [Allocation; 2],
    pub(crate) last_delta: [Allocation; 2],
    pub(crate) dependency: [f64; 2],
    pub(crate) leakage: [f64; 2],
    pub(crate) capture: [[f64; 3]; 2],
    pub(crate) house: House,
    pub(crate) extra: Extra,
    pub(crate) last_given: Vec<f64>,
    pub(crate) last_received: Vec<f64>,
    pub(crate) rng: RngSplitMix,
    pub(crate) log: Vec<Event>,
}

impl GatewaySim {
    /// Starts the given scenario in year 0 with a sensible first basket.
    pub fn new(scenario: ScenarioId, seed: u64) -> Self {
        let spec = spec::spec(scenario);
        let mut namer = RngSplitMix::new(seed ^ 0x6A7E_0001);
        let extra = season::initial_extra(scenario, &mut namer);
        let lines = spec.lines.len();
        let mut sim = Self {
            spec,
            seed,
            year: 0,
            basket: vec![0; lines],
            policy: 0,
            knowledge: [KNOWLEDGE_START; 2],
            allocation: spec.allocation,
            last_delta: [[0.0; 3]; 2],
            dependency: [0.0; 2],
            leakage: [0.0; 2],
            capture: [[0.0; 3]; 2],
            house: House {
                wealth: HOUSE_START,
                last_gain: 0.0,
            },
            extra,
            last_given: vec![0.0; lines],
            last_received: vec![0.0; lines],
            rng: RngSplitMix::new(seed ^ ((scenario.index() as u64 + 1) << 32)),
            log: Vec::new(),
        };
        sim.basket = season::starter_basket(scenario);
        sim
    }

    /// The scenario being played.
    pub fn scenario(&self) -> ScenarioId {
        self.spec.id
    }

    /// Constants of the scenario.
    pub fn spec(&self) -> &'static ScenarioSpec {
        self.spec
    }

    /// Seed the simulation was created with.
    pub fn seed(&self) -> u64 {
        self.seed
    }

    /// Current year, which is also the number of seasons played.
    pub fn year(&self) -> u32 {
        self.year
    }

    /// The house's books.
    pub fn house(&self) -> &House {
        &self.house
    }

    /// Scenario-specific state.
    pub fn extra(&self) -> &Extra {
        &self.extra
    }

    /// The season log, oldest first.
    pub fn log(&self) -> &[Event] {
        &self.log
    }

    /// The basket quantities, one per line.
    pub fn basket(&self) -> &[u32] {
        &self.basket
    }

    /// Sets one line of the basket, clamped to its maximum.
    pub fn set_quantity(&mut self, line: usize, quantity: u32) {
        if let Some(spec) = self.spec.lines.get(line) {
            self.basket[line] = quantity.min(spec.max);
        }
    }

    /// Changes one line by a number of steps (negative to reduce).
    pub fn adjust(&mut self, line: usize, steps: i32) {
        let Some(spec) = self.spec.lines.get(line) else {
            return;
        };
        let moved = self.basket[line] as i64 + steps as i64 * spec.step as i64;
        self.basket[line] = moved.clamp(0, spec.max as i64) as u32;
    }

    /// Empties the basket.
    pub fn clear_basket(&mut self) {
        self.basket.iter_mut().for_each(|q| *q = 0);
    }

    /// Current policy level (diversion, markup or vassal dress depending on the scenario).
    pub fn policy(&self) -> usize {
        self.policy
    }

    /// Number of policy levels of this scenario.
    pub fn policy_levels(&self) -> usize {
        match self.spec.id {
            ScenarioId::PlanMarket => DIVERSION_LEVELS.len(),
            ScenarioId::BandCompany => self.spec.frictions.len(),
            ScenarioId::ConfederationEmpire => 2,
        }
    }

    /// Moves to the next policy level.
    pub fn cycle_policy(&mut self) {
        self.policy = (self.policy + 1) % self.policy_levels();
    }

    /// Share of the house's retained flow (the house's margin rate).
    pub fn friction(&self) -> f64 {
        let frictions = self.spec.frictions;
        frictions[self.policy.min(frictions.len() - 1)]
    }

    /// Knowledge of Partner of a side, in [0, 1].
    pub fn knowledge(&self, side: Side) -> f64 {
        self.knowledge[side.index()]
    }

    /// Relative error (sigma / gross value) of the estimate of a side's gain.
    pub fn sigma_relative(&self, side: Side) -> f64 {
        SIGMA_BASE / (1.0 + SIGMA_KNOWLEDGE_FACTOR * self.knowledge(side))
    }

    /// Current allocation simplex of a side.
    pub fn allocation(&self, side: Side) -> Allocation {
        self.allocation[side.index()]
    }

    /// Starting allocation simplex of a side.
    pub fn allocation_start(&self, side: Side) -> Allocation {
        self.spec.allocation[side.index()]
    }

    /// Allocation shift of a side in the last season.
    pub fn allocation_delta(&self, side: Side) -> Allocation {
        self.last_delta[side.index()]
    }

    /// Dependency of a side on the partner's critical goods, in [0, 1].
    pub fn dependency(&self, side: Side) -> f64 {
        self.dependency[side.index()]
    }

    /// Cumulative information leakage into a side.
    pub fn leakage(&self, side: Side) -> f64 {
        self.leakage[side.index()]
    }

    /// Cumulative gains of the three domestic actors of a side, in the side's own units.
    pub fn captured(&self, side: Side) -> [f64; 3] {
        self.capture[side.index()]
    }

    /// Goods the house took from each line's giver in the last season.
    pub fn last_given(&self) -> &[f64] {
        &self.last_given
    }

    /// Goods each line's receiver got in the last season (after the house's cut).
    pub fn last_received(&self) -> &[f64] {
        &self.last_received
    }

    /// The gateway's quarantine q_gateway right now (diversion to the black market leaks).
    pub fn quarantine(&self) -> f64 {
        (self.spec.quarantine - 0.4 * self.diversion()).max(0.0)
    }

    /// Share of tools diverted to the black market at the current policy level.
    pub fn diversion(&self) -> f64 {
        match self.extra {
            Extra::Plan(_) => DIVERSION_LEVELS[self.policy.min(DIVERSION_LEVELS.len() - 1)],
            _ => 0.0,
        }
    }

    /// Whether the court's gift dress is on (confederation x empire).
    pub fn dress_on(&self) -> bool {
        matches!(self.extra, Extra::Steppe(_)) && self.policy == 1
    }

    /// Whether the border market is closed this season.
    pub fn market_closed(&self) -> bool {
        match &self.extra {
            Extra::Steppe(s) => !s.market_open || s.edict_years > 0,
            _ => false,
        }
    }

    /// Opens or closes the border market (confederation x empire only).
    pub fn set_market_open(&mut self, open: bool) {
        if let Extra::Steppe(s) = &mut self.extra {
            s.market_open = open;
        }
    }

    /// Chance of a raid this coming season at current loyalty and market status.
    pub fn raid_probability(&self) -> f64 {
        match &self.extra {
            Extra::Steppe(s) => season::raid_chance(s.loyalty, self.market_closed()),
            _ => 0.0,
        }
    }
}
