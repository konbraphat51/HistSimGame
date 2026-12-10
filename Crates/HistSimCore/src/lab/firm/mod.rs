//! Firm lab model: one cloth mill owned by one house under five host regimes (PlayableFirms.md §3-§5, §4.1).
//!
//! The world stream (demand, harvest, deliveries, political draws) depends only on the seed, so the same seed
//! gives the same shocks under every host; each host has its own stream for the outcomes of the player's actions.

mod compare;
mod events;
mod host;
mod verbs;
mod world;
mod year;

#[cfg(test)]
mod tests;

pub use compare::{HostSummary, apply_default_policy, compare_hosts};
pub use events::{Blocked, EndCause, Event, EventKind, Figure, NotNow, RefoundError, Risk};
pub use host::{Absence, Host, Requirement, Stock, Verb, absent_of, verbs_of};
pub use world::{ELECTION_PERIOD, Shocks, World};

use crate::rng::RngSplitMix;

/// Cash that corresponds to a full Liquidity stock (illustrative unit).
pub const CASH_SCALE: f64 = 100.0;
/// Capital below which a house with a dead entity has nothing left to refound with (PlayableFirms.md §4.1).
pub const HOUSE_MIN: f64 = 5.0;
/// Capital the house can invest in a refounded entity at most.
pub const REFOUND_MAX: f64 = 60.0;
/// Capacity of the mill every host starts with (units of cloth per year).
pub const START_CAPACITY: f64 = 100.0;
/// Cash the house starts with.
pub const START_CASH: f64 = 60.0;
/// Attention regained per year before the span-of-control cap (Penrose 1959, PlayableFirms.md §4).
const ATTENTION_REGAIN: f64 = 0.45;

/// Binding stock: the one whose shortage blocks the most currently available verbs.
#[derive(Clone, Debug, PartialEq)]
pub struct Binding {
    /// The stock.
    pub stock: Stock,
    /// Verbs it blocks now (empty when nothing is blocked yet).
    pub blocked: Vec<Verb>,
    /// When nothing is blocked: the relative margin of the tightest requirement of the binding stock.
    pub slack: f64,
    /// When nothing is blocked: the verb whose requirement is tightest.
    pub limiting: Option<Verb>,
}

/// State of the liberal host.
#[derive(Clone, Debug)]
pub(super) struct LiberalState {
    pub price_idx: usize,
    pub share: f64,
    pub rival_cap: f64,
    pub share_price: f64,
    pub tariff_years: u32,
}

/// State of the developmental host.
#[derive(Clone, Debug)]
pub(super) struct MinistryState {
    pub target: f64,
    pub accepted: bool,
    pub misses: u32,
}

/// State of the planning host.
#[derive(Clone, Debug)]
pub(super) struct PlanState {
    pub target: f64,
    pub hoard: f64,
    pub below: u32,
    pub padding: bool,
    pub pad_streak: u32,
    pub expedited: f64,
    pub storm: bool,
}

/// State of the tributary host.
#[derive(Clone, Debug)]
pub(super) struct TributeState {
    pub farm_years: u32,
    pub rate_idx: usize,
    pub compliance: f64,
}

/// State of the patronal host.
#[derive(Clone, Debug)]
pub(super) struct PatronState {
    pub strength: f64,
    pub insider: f64,
}

/// One house, its current legal entity and the host regime around it.
#[derive(Clone, Debug)]
pub struct FirmSim {
    pub(super) seed: u64,
    pub(super) host: Host,
    pub(super) world: World,
    pub(super) rng: RngSplitMix,
    pub(super) year: u32,
    pub(super) alive: bool,
    pub(super) ended: Option<(EndCause, u32)>,
    pub(super) house_alive: bool,
    pub(super) entities: u32,
    pub(super) founded_year: u32,
    pub(super) capacity: f64,
    pub(super) cash: f64,
    pub(super) debt: f64,
    pub(super) wage: f64,
    pub(super) stocks: [f64; 5],
    pub(super) kept: f64,
    pub(super) used: Vec<Verb>,
    pub(super) log: Vec<Event>,
    pub(super) figures: Vec<(Figure, f64)>,
    pub(super) risks: Vec<(Risk, f64)>,
    pub(super) binding_years: [u32; 5],
    pub(super) lib: LiberalState,
    pub(super) dev: MinistryState,
    pub(super) plan: PlanState,
    pub(super) trib: TributeState,
    pub(super) pat: PatronState,
}

impl FirmSim {
    /// Creates a house with its mill under `host`.
    pub fn new(seed: u64, host: Host) -> Self {
        let mut sim = Self {
            seed,
            host,
            world: World::new(seed),
            rng: RngSplitMix::new(seed ^ host.salt()),
            year: 0,
            alive: true,
            ended: None,
            house_alive: true,
            entities: 1,
            founded_year: 0,
            capacity: START_CAPACITY,
            cash: START_CASH,
            debt: 0.0,
            wage: 1.0,
            stocks: [0.0; 5],
            kept: 0.0,
            used: Vec::new(),
            log: Vec::new(),
            figures: Vec::new(),
            risks: Vec::new(),
            binding_years: [0; 5],
            lib: LiberalState::fresh(START_CAPACITY),
            dev: MinistryState::fresh(),
            plan: PlanState::fresh(),
            trib: TributeState::fresh(),
            pat: PatronState::fresh(),
        };
        sim.reset_stocks();
        sim
    }

    /// The seed.
    pub fn seed(&self) -> u64 {
        self.seed
    }

    /// The host regime.
    pub fn host(&self) -> Host {
        self.host
    }

    /// Years elapsed (a turn is one year).
    pub fn year(&self) -> u32 {
        self.year
    }

    /// The turn in progress (one more than the completed years); log entries carry it.
    pub fn turn(&self) -> u32 {
        self.year + 1
    }

    /// Whether the legal entity is alive.
    pub fn is_alive(&self) -> bool {
        self.alive
    }

    /// Whether the house still exists (PlayableFirms.md §4.1).
    pub fn is_house_alive(&self) -> bool {
        self.house_alive
    }

    /// Cause and year in which the current legal entity ended.
    pub fn ended(&self) -> Option<(EndCause, u32)> {
        self.ended
    }

    /// Ordinal of the current (or last) legal entity, starting at 1.
    pub fn entity_number(&self) -> u32 {
        self.entities
    }

    /// Years the current (or last) entity existed.
    pub fn entity_age(&self) -> u32 {
        self.ended.map_or(self.year, |(_, y)| y) - self.founded_year
    }

    /// Cash of the entity.
    pub fn cash(&self) -> f64 {
        self.cash
    }

    /// Debt of the entity.
    pub fn debt(&self) -> f64 {
        self.debt
    }

    /// Plant capacity.
    pub fn capacity(&self) -> f64 {
        self.capacity
    }

    /// Capital the house holds outside the entity (dividends, hidden or offshore wealth, bonuses).
    pub fn kept(&self) -> f64 {
        self.kept
    }

    /// Value the house has inside the entity (zero when the state owns the plant or the entity ended).
    pub fn entity_equity(&self) -> f64 {
        if !self.alive || self.host == Host::Planning {
            return 0.0;
        }
        let farm = if self.trib.farm_years > 0 { 30.0 } else { 0.0 };
        (self.capacity + self.cash + farm - self.debt).max(0.0)
    }

    /// Total capital of the house: entity equity plus what it kept.
    pub fn house_capital(&self) -> f64 {
        self.entity_equity() + self.kept
    }

    /// Level of a stock in [0, 1] (Liquidity may exceed 1).
    pub fn stock(&self, stock: Stock) -> f64 {
        match stock {
            Stock::Liquidity => (self.cash / CASH_SCALE).max(0.0),
            other => self.stocks[other.index()],
        }
    }

    /// The log, oldest first.
    pub fn log(&self) -> &[Event] {
        &self.log
    }

    /// Figures of the last year (world conditions and ledger).
    pub fn figures(&self) -> &[(Figure, f64)] {
        &self.figures
    }

    /// Risks applied in the last year, with their probabilities.
    pub fn risks(&self) -> &[(Risk, f64)] {
        &self.risks
    }

    /// Years in which each stock was binding, indexed by [`Stock::index`].
    pub fn binding_years(&self) -> [u32; 5] {
        self.binding_years
    }

    /// The stock that was binding most often (ties go to the earlier stock).
    pub fn most_binding_stock(&self) -> Stock {
        let mut best = Stock::Control;
        for stock in Stock::ALL {
            if self.binding_years[stock.index()] > self.binding_years[best.index()] {
                best = stock;
            }
        }
        best
    }

    /// Whether the player pads the reports (planning host).
    pub fn is_padding(&self) -> bool {
        self.plan.padding
    }

    /// Current plan target (planning host).
    pub fn plan_target(&self) -> f64 {
        self.plan.target
    }

    /// Plan fulfilment of the last year as a ratio, if there was one.
    pub fn last_fulfilment(&self) -> Option<f64> {
        self.figure(Figure::FulfilmentPct).map(|p| p / 100.0)
    }

    /// Looks up a figure of the last year.
    pub fn figure(&self, figure: Figure) -> Option<f64> {
        self.figures
            .iter()
            .find(|(f, _)| *f == figure)
            .map(|(_, v)| *v)
    }

    /// Current state numbers of the host (price, debt, plan target, collection rate, patron strength...).
    pub fn state_figures(&self) -> Vec<(Figure, f64)> {
        let pct = |v: f64| (v * 100.0).round();
        match self.host {
            Host::Liberal => vec![
                (Figure::PricePct, pct(year::PRICES[self.lib.price_idx])),
                (Figure::Capacity, self.capacity.round()),
                (Figure::Debt, self.debt.round()),
                (Figure::WagePct, pct(self.wage)),
                (Figure::TariffYears, self.lib.tariff_years as f64),
            ],
            Host::Developmental => vec![
                (Figure::NextTarget, self.dev.target.round()),
                (Figure::Misses, self.dev.misses as f64),
                (Figure::Capacity, self.capacity.round()),
                (Figure::Debt, self.debt.round()),
            ],
            Host::Planning => vec![
                (Figure::NextTarget, self.plan.target.round()),
                (Figure::Hoard, self.plan.hoard.round()),
                (Figure::Padding, f64::from(self.plan.padding)),
                (Figure::BelowYears, self.plan.below as f64),
            ],
            Host::Tributary => vec![
                (Figure::FarmYears, self.trib.farm_years as f64),
                (
                    Figure::CollectionPct,
                    pct(year::COLLECTION_RATES[self.trib.rate_idx]),
                ),
                (Figure::CompliancePct, pct(self.trib.compliance)),
                (Figure::SecuredWealth, self.kept.round()),
            ],
            Host::Patronal => vec![
                (Figure::PatronPct, pct(self.pat.strength)),
                (Figure::InsiderPct, pct(self.pat.insider)),
                (Figure::ProtectionPct, pct(self.protection())),
                (Figure::SecuredWealth, self.kept.round()),
            ],
        }
    }

    /// The numbers the house judges itself by in this host (PlayableFirms.md §4 "Success metrics").
    pub fn yardstick(&self) -> Vec<(Figure, f64)> {
        let pct = |v: f64| (v * 100.0).round();
        match self.host {
            Host::Liberal => vec![
                (Figure::Profit, self.figure(Figure::Profit).unwrap_or(0.0)),
                (Figure::SharePct, pct(self.lib.share)),
            ],
            Host::Developmental => vec![
                (Figure::Exports, self.figure(Figure::Exports).unwrap_or(0.0)),
                (Figure::Capacity, self.capacity.round()),
            ],
            Host::Planning => vec![
                (
                    Figure::FulfilmentPct,
                    self.figure(Figure::FulfilmentPct).unwrap_or(0.0),
                ),
                (Figure::Tenure, self.entity_age() as f64),
            ],
            Host::Tributary => vec![
                (Figure::SecuredWealth, self.kept.round()),
                (Figure::FavourPct, pct(self.stocks[Stock::Control.index()])),
            ],
            Host::Patronal => vec![(Figure::AssetsRetained, self.house_capital().round())],
        }
    }

    /// Protection against raids in the patronal host (patron favour, patron strength, insider).
    pub(super) fn protection(&self) -> f64 {
        (0.45 * self.stocks[Stock::Control.index()]
            + 0.45 * self.pat.strength
            + 0.5 * self.pat.insider)
            .clamp(0.0, 1.0)
    }

    /// Attention ceiling: more plant per manager leaves less attention (Penrose 1959).
    pub(super) fn attention_cap(&self) -> f64 {
        (1.0 - 0.15 * ((self.capacity - START_CAPACITY) / 25.0).max(0.0)).clamp(0.4, 1.0)
    }

    pub(super) fn note(&mut self, kind: EventKind) {
        self.log.push(Event {
            year: self.turn(),
            kind,
        });
    }

    fn reset_stocks(&mut self) {
        let control = match self.host {
            Host::Liberal => 0.7,
            Host::Developmental | Host::Planning => 0.6,
            Host::Tributary | Host::Patronal => 0.5,
        };
        self.stocks = [control, 1.0, 0.6, 0.0, 0.65];
    }

    /// Founds a new legal entity from the capital the house kept (PlayableFirms.md §4.1).
    pub fn refound(&mut self) -> Result<(), RefoundError> {
        if self.alive {
            return Err(RefoundError::EntityAlive);
        }
        if !self.house_alive {
            return Err(RefoundError::HouseEnded);
        }
        let (invested, capacity) = if self.host == Host::Planning {
            (0.0, 70.0)
        } else {
            let invested = self.kept.min(REFOUND_MAX);
            (invested, 40.0 + 0.8 * invested)
        };
        self.kept -= invested;
        self.entities += 1;
        self.alive = true;
        self.ended = None;
        self.founded_year = self.year;
        self.capacity = capacity;
        self.cash = 10.0;
        self.debt = 0.0;
        self.wage = 1.0;
        self.lib = LiberalState::fresh(capacity);
        self.dev = MinistryState::fresh();
        self.plan = PlanState::fresh();
        self.trib = TributeState::fresh();
        self.pat = PatronState::fresh();
        self.reset_stocks();
        self.stocks[Stock::Reputation.index()] = 0.3;
        self.used.clear();
        self.note(EventKind::Refounded {
            capital: invested.round() as i32,
        });
        Ok(())
    }

    /// Ends the current entity and settles what the house keeps; may end the house (PlayableFirms.md §4.1).
    pub(super) fn end_entity(&mut self, cause: EndCause) {
        let equity = self.entity_equity();
        let salvage = match cause {
            EndCause::Takeover => 0.3 * equity,
            EndCause::Merged => 0.2 * equity,
            _ => 0.0,
        };
        self.kept += salvage;
        let group_lost = match cause {
            EndCause::Confiscated if self.kept < 5.0 => self.rng.next_f64() < 0.4,
            EndCause::Dismissed if self.plan.padding => self.rng.next_f64() < 0.3,
            _ => false,
        };
        self.alive = false;
        self.ended = Some((cause, self.turn()));
        self.capacity = 0.0;
        self.cash = 0.0;
        self.debt = 0.0;
        self.note(EventKind::Ended(cause));
        if group_lost || self.kept < HOUSE_MIN {
            self.house_alive = false;
            self.note(EventKind::HouseEnded);
        }
    }
}

impl LiberalState {
    fn fresh(capacity: f64) -> Self {
        let rival_cap = year::RIVAL_CAPACITY;
        Self {
            price_idx: 1,
            share: capacity / (capacity + rival_cap),
            rival_cap,
            share_price: 1.2,
            tariff_years: 0,
        }
    }
}

impl MinistryState {
    fn fresh() -> Self {
        Self {
            target: year::START_EXPORT_TARGET,
            accepted: false,
            misses: 0,
        }
    }
}

impl PlanState {
    fn fresh() -> Self {
        Self {
            target: year::START_PLAN_TARGET,
            hoard: 0.0,
            below: 0,
            padding: false,
            pad_streak: 0,
            expedited: 0.0,
            storm: false,
        }
    }
}

impl TributeState {
    fn fresh() -> Self {
        Self {
            farm_years: 0,
            rate_idx: 1,
            compliance: 0.8,
        }
    }
}

impl PatronState {
    fn fresh() -> Self {
        Self {
            strength: 0.5,
            insider: 0.0,
        }
    }
}
